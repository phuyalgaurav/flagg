-- Apply to the Supabase project used for payment tests.
begin;

create table public.flag_pass (
  user_id uuid primary key references auth.users (id) on delete cascade,
  access_until timestamptz not null
);

create table public.checkout_orders (
  id uuid primary key,
  user_id uuid not null references auth.users (id) on delete cascade,
  provider text not null check (provider in ('esewa', 'khalti', 'fonepay')),
  provider_reference text,
  provider_checkout_url text,
  transaction_id text,
  amount_minor integer not null check (amount_minor > 0),
  currency text not null check (currency = 'NPR'),
  status text not null default 'pending'
    check (status in ('pending', 'paid', 'refunded', 'canceled', 'expired')),
  created_at timestamptz not null default clock_timestamp(),
  last_checked_at timestamptz not null default '-infinity',
  settled_at timestamptz,
  revoked_at timestamptz,
  unique (provider, provider_reference),
  unique (provider, transaction_id),
  check (status <> 'paid' or (transaction_id is not null and settled_at is not null)),
  check (revoked_at is null or status in ('refunded', 'canceled'))
);

create index checkout_orders_user_date on public.checkout_orders (user_id, created_at desc);
create index checkout_orders_reconcile on public.checkout_orders (last_checked_at, created_at)
  where status in ('pending', 'paid') and provider_reference is not null;

alter table public.flag_pass enable row level security;
alter table public.checkout_orders enable row level security;

revoke all on public.flag_pass, public.checkout_orders from public, anon, authenticated, service_role;
grant select on public.flag_pass to authenticated;
grant select (id, user_id, provider, amount_minor, currency, status, created_at, settled_at, revoked_at)
  on public.checkout_orders to authenticated;
grant select, insert, update, delete on public.flag_pass to service_role;
grant select, insert on public.checkout_orders to service_role;
grant update (provider_reference, provider_checkout_url, transaction_id, status, last_checked_at, settled_at, revoked_at)
  on public.checkout_orders to service_role;

create policy own_test_pass on public.flag_pass for select to authenticated
  using ((select auth.uid()) = user_id);
create policy own_test_orders on public.checkout_orders for select to authenticated
  using ((select auth.uid()) = user_id);

create function public.reserve_flagg_test_checkout(
  p_id uuid,
  p_user_id uuid,
  p_provider text,
  p_amount_minor integer
) returns boolean
  language plpgsql security invoker set search_path = ''
as $$
declare
  checkout public.checkout_orders%rowtype;
begin
  if p_provider is null or p_provider not in ('khalti', 'esewa')
    or p_amount_minor is distinct from 39900 then
    raise check_violation using message = 'Invalid Flag Pass test order';
  end if;

  perform pg_catalog.pg_advisory_xact_lock(4012, pg_catalog.hashtext(p_user_id::text));
  select * into checkout from public.checkout_orders where id = p_id;
  if found then
    if checkout.user_id = p_user_id and checkout.provider = p_provider
      and checkout.amount_minor = p_amount_minor then
      return false;
    end if;
    raise unique_violation using message = 'Checkout identifier already used';
  end if;

  if (
    select count(*) from public.checkout_orders
    where user_id = p_user_id and created_at >= clock_timestamp() - interval '15 minutes'
  ) >= 8 then
    raise exception 'Recent checkout attempt limit exceeded';
  end if;

  insert into public.checkout_orders
    (id, user_id, provider, provider_reference, amount_minor, currency)
  values (
    p_id, p_user_id, p_provider,
    case when p_provider = 'esewa' then p_id::text end, p_amount_minor, 'NPR'
  );
  return true;
end;
$$;

revoke all on function public.reserve_flagg_test_checkout(uuid, uuid, text, integer)
  from public, anon, authenticated, service_role;
grant execute on function public.reserve_flagg_test_checkout(uuid, uuid, text, integer) to service_role;

create function public.apply_flagg_test_checkout_verification(
  p_order_id uuid,
  p_status text,
  p_transaction_id text default null
) returns void
  language plpgsql security invoker set search_path = ''
as $$
declare
  checkout public.checkout_orders%rowtype;
  purchase record;
  deadline timestamptz;
begin
  if p_status not in ('paid', 'pending', 'refunded', 'canceled', 'expired') or p_status is null then
    raise exception 'Invalid verified checkout status';
  end if;

  select * into strict checkout from public.checkout_orders where id = p_order_id;
  perform pg_catalog.pg_advisory_xact_lock(4012, pg_catalog.hashtext(checkout.user_id::text));
  select * into strict checkout from public.checkout_orders where id = p_order_id for update;

  if checkout.provider_reference is null then
    raise exception 'Order does not have an authoritative provider reference';
  end if;
  update public.checkout_orders set last_checked_at = clock_timestamp() where id = p_order_id;

  -- Provider reversals are terminal. A delayed success cannot restore access.
  if checkout.status in ('refunded', 'canceled', 'expired') or p_status = 'pending' then
    return;
  end if;

  if p_status = 'paid' then
    if p_transaction_id is null or char_length(p_transaction_id) not between 1 and 128 then
      raise exception 'Missing verified provider transaction id';
    end if;
    if checkout.status = 'paid' then
      if checkout.transaction_id <> p_transaction_id then
        raise exception 'Conflicting verified provider transaction id';
      end if;
      return;
    end if;
    update public.checkout_orders
    set status = 'paid', transaction_id = p_transaction_id, settled_at = clock_timestamp()
    where id = p_order_id;
  elsif p_status in ('refunded', 'canceled') then
    update public.checkout_orders
    set status = p_status, revoked_at = clock_timestamp()
    where id = p_order_id;
  elsif p_status = 'expired' and checkout.status = 'pending' then
    update public.checkout_orders set status = 'expired' where id = p_order_id;
  else
    return;
  end if;

  -- Rebuild the owner's prepaid access from their remaining verified purchases.
  -- The account lock serializes grants and reversals across different orders.
  for purchase in
    select settled_at from public.checkout_orders
    where user_id = checkout.user_id and status = 'paid'
    order by settled_at, id
  loop
    deadline := greatest(purchase.settled_at, deadline) + interval '720 hours';
  end loop;

  if deadline is null then
    delete from public.flag_pass where user_id = checkout.user_id;
  else
    insert into public.flag_pass (user_id, access_until) values (checkout.user_id, deadline)
    on conflict (user_id) do update set access_until = excluded.access_until;
  end if;
end;
$$;

revoke all on function public.apply_flagg_test_checkout_verification(uuid, text, text)
  from public, anon, authenticated, service_role;
grant execute on function public.apply_flagg_test_checkout_verification(uuid, text, text) to service_role;

commit;
