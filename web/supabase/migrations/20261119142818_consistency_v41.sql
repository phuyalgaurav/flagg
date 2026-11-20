-- v4.1 test-ledger compatibility. No live deployment is performed by this file.
begin;
alter table public.checkout_orders add column plan_id text not null default 'legacy-399';
alter table public.checkout_orders add column duration_seconds integer not null default 2592000;
alter table public.checkout_orders add constraint checkout_duration_positive check (duration_seconds > 0);
grant select (plan_id, duration_seconds) on public.checkout_orders to authenticated;
revoke execute on function public.reserve_flagg_test_checkout(uuid,uuid,text,integer) from service_role;
create function public.reserve_flagg_test_checkout_v41(p_id uuid,p_user_id uuid,p_provider text,p_plan_id text)
returns boolean language plpgsql security invoker set search_path = '' as $$
declare checkout public.checkout_orders%rowtype; amount integer; duration integer;
begin
 select p.a,p.d into amount,duration from (values
  ('weekly',14900,604800),('monthly',29900,2592000),('half-year',99900,15552000)
 ) as p(id,a,d) where p.id=p_plan_id;
 if amount is null or p_provider is null or p_provider not in ('esewa','khalti') then
  raise check_violation using message='Invalid prepaid product';
 end if;
 perform pg_catalog.pg_advisory_xact_lock(4012, pg_catalog.hashtext(p_user_id::text));
 select * into checkout from public.checkout_orders where id=p_id;
 if found then
  if checkout.user_id=p_user_id and checkout.provider=p_provider and checkout.plan_id=p_plan_id
   and checkout.amount_minor=amount and checkout.duration_seconds=duration then return false; end if;
  raise unique_violation using message='Checkout identifier already used';
 end if;
 if (select count(*) from public.checkout_orders where user_id=p_user_id
     and created_at>=clock_timestamp()-interval '15 minutes')>=8 then
  raise exception 'Recent checkout attempt limit exceeded';
 end if;
 insert into public.checkout_orders(id,user_id,provider,provider_reference,amount_minor,currency,plan_id,duration_seconds)
 values(p_id,p_user_id,p_provider,case when p_provider='esewa' then p_id::text end,amount,'NPR',p_plan_id,duration);
 return true;
end; $$;
revoke all on function public.reserve_flagg_test_checkout_v41(uuid,uuid,text,text) from public,anon,authenticated,service_role;
grant execute on function public.reserve_flagg_test_checkout_v41(uuid,uuid,text,text) to service_role;
create or replace function public.apply_flagg_test_checkout_verification(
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
    select settled_at, duration_seconds from public.checkout_orders
    where user_id = checkout.user_id and status = 'paid'
    order by settled_at, id
  loop
    deadline := greatest(purchase.settled_at, deadline) + pg_catalog.make_interval(secs => purchase.duration_seconds);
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
