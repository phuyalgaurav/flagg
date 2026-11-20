import { PGlite } from '@electric-sql/pglite';
import fs from 'node:fs';
const db=new PGlite();
await db.exec(`create role anon; create role authenticated; create role service_role;
create schema auth; create table auth.users(id uuid primary key);
create function auth.uid() returns uuid language sql as 'select null::uuid';`);
const root=new URL('../supabase/migrations/',import.meta.url);
const migration=name=>new URL(name,root);
await db.exec(fs.readFileSync(migration('20261116195910_flagg_test_checkout.sql'),'utf8'));
const legacyUser='00000000-0000-4000-8000-000000000002';
const legacyOrder='20000000-0000-4000-8000-000000000001';
await db.query('insert into auth.users values ($1)',[legacyUser]);
await db.query('select public.reserve_flagg_test_checkout($1,$2,$3,$4)',[legacyOrder,legacyUser,'esewa',39900]);
await db.query('select public.apply_flagg_test_checkout_verification($1,$2,$3)',[legacyOrder,'paid','legacy-transaction']);
await db.exec(fs.readFileSync(migration('20261119142818_consistency_v41.sql'),'utf8'));
const legacy=await db.query('select amount_minor,duration_seconds,plan_id from checkout_orders where id=$1',[legacyOrder]);
if(legacy.rows[0].amount_minor!==39900||legacy.rows[0].duration_seconds!==2592000||legacy.rows[0].plan_id!=='legacy-399')throw Error('Historical order repriced');

const uid='00000000-0000-4000-8000-000000000001';await db.query('insert into auth.users values ($1)',[uid]);
for(const [i,plan,amount,days] of [[1,'weekly',14900,7],[2,'monthly',29900,30],[3,'half-year',99900,180]]){
 const id=`10000000-0000-4000-8000-${String(i).padStart(12,'0')}`;
 let r=await db.query('select public.reserve_flagg_test_checkout_v41($1,$2,$3,$4) as created',[id,uid,'esewa',plan]);if(r.rows[0].created!==true)throw Error('not created');
 r=await db.query('select amount_minor,duration_seconds from checkout_orders where id=$1',[id]);if(r.rows[0].amount_minor!==amount||r.rows[0].duration_seconds!==days*86400)throw Error('snapshot mismatch');
 r=await db.query('select public.reserve_flagg_test_checkout_v41($1,$2,$3,$4) as created',[id,uid,'esewa',plan]);if(r.rows[0].created!==false)throw Error('replay');
 await db.query('select public.apply_flagg_test_checkout_verification($1,$2,$3)',[id,'paid','provider-'+i]);
 await db.query('select public.apply_flagg_test_checkout_verification($1,$2,$3)',[id,'paid','provider-'+i]);
}
const r=await db.query(`select extract(epoch from (access_until-(select min(settled_at) from checkout_orders where status='paid' and user_id='00000000-0000-4000-8000-000000000001')))/86400 as days from flag_pass where user_id='00000000-0000-4000-8000-000000000001'`);
if(Math.abs(Number(r.rows[0].days)-217)>0.01)throw Error('Stack duration incorrect');
const id='10000000-0000-4000-8000-000000000003';await db.query('select public.apply_flagg_test_checkout_verification($1,$2,$3)',[id,'refunded',null]);
const after=await db.query(`select extract(epoch from (access_until-(select min(settled_at) from checkout_orders where status='paid' and user_id='00000000-0000-4000-8000-000000000001')))/86400 as days from flag_pass where user_id='00000000-0000-4000-8000-000000000001'`);
if(Math.abs(Number(after.rows[0].days)-37)>0.01)throw Error('Refund duration incorrect');
let rejected=false;try{await db.query('select public.reserve_flagg_test_checkout_v41($1,$2,$3,$4)',['10000000-0000-4000-8000-000000000004',uid,'esewa','invalid']);}catch{rejected=true;}if(!rejected)throw Error('Invalid plan accepted');
let mismatch=false;try{await db.query('select public.reserve_flagg_test_checkout_v41($1,$2,$3,$4)',['10000000-0000-4000-8000-000000000001',uid,'esewa','monthly']);}catch{mismatch=true;}if(!mismatch)throw Error('Conflicting replay accepted');
await db.exec('set role authenticated');let denied=false;try{await db.query('select public.reserve_flagg_test_checkout_v41($1,$2,$3,$4)',['10000000-0000-4000-8000-000000000005',uid,'esewa','weekly']);}catch{denied=true;}await db.exec('reset role');if(!denied)throw Error('Public client can grant checkout');
await db.close();console.log('PostgreSQL engine: both migrations applied; all prices/durations, duplicate admission/payment, 217-day stacking, 180-day refund invalid product rejection, conflicting replay, authenticated-role denial and historical order preservation passed.');
