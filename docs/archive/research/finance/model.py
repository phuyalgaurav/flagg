from math import ceil, floor
import json
trial=[800,1200,1800,2500,3200,4000,4800,5500,6200,7000,7800,8500]
a={'price':399,'vat':0.13,'refund':0.02,'web_share':0.9,'web_fee':0.03,'store_fee':0.15,'fx':150.58,'relay_usd':24,'relay_min':6,'paid_per_relay':250,'relay_allowance_gib':4000,'trial_gib':0.15,'paid_gib':10,'overage_usd_gib':0.01,'platform_usd':100,'support_per_paid':20,'trial_other':1,'salary':150000,'salary_step':75000,'salary_step_customers':2000,'admin':10000,'contingency':0.1,'prelaunch':3000000}
cases={'Downside':{'conv':.02,'retention':.60,'cac':1000},'Base':{'conv':.05,'retention':.80,'cac':500},'Upside':{'conv':.10,'retention':.90,'cac':350}}
def calculate(case,price=399):
 s=cases[case]; prev=0; cumul=0; result=[]
 for m,t in enumerate(trial,1):
  new=round(t*s['conv']); retained=round(prev*s['retention']); paid=retained+new
  billings=paid*price; refunds=billings*a['refund']; vat=(billings-refunds)*a['vat']/(1+a['vat']); net=(billings-refunds)-vat
  fees=(billings-refunds)*(a['web_share']*a['web_fee']+(1-a['web_share'])*a['store_fee'])
  nodes=max(a['relay_min'],ceil(paid/a['paid_per_relay']))
  relay=nodes*a['relay_usd']*a['fx']; traffic=paid*a['paid_gib']+t*a['trial_gib']; over=max(0,traffic-nodes*a['relay_allowance_gib'])*a['overage_usd_gib']*a['fx']
  support=paid*a['support_per_paid']; free=t*a['trial_other']; platform=a['platform_usd']*a['fx']; salary=a['salary']+floor(paid/a['salary_step_customers'])*a['salary_step']; marketing=new*s['cac']; admin=a['admin']
  cogs=fees+relay+over+support+free+platform
  gross=net-cogs
  subtotal=cogs+salary+marketing+admin
  contingency=subtotal*a['contingency']; cost=subtotal+contingency
  profit=net-cost; cumul+=profit
  result.append({'month':m,'trials':t,'new':new,'retained':retained,'paid':paid,'billings':billings,'refunds':refunds,'vat':vat,'revenue':net,'fees':fees,'nodes':nodes,'relay':relay,'traffic_gib':traffic,'overage':over,'support':support,'free':free,'platform':platform,'salary':salary,'marketing':marketing,'admin':admin,'cogs':cogs,'gross_profit':gross,'gross_margin':gross/net,'contingency':contingency,'cost':cost,'profit':profit,'margin':profit/net,'cumulative':cumul})
  prev=paid
 return result
out={'assumptions':a,'cases':cases,'months':{case:calculate(case) for case in cases}}
with open('tmp/finance/model.json','w') as f:json.dump(out,f,indent=2)
for case,rows in out['months'].items():
 r=rows[-1];print(case,'M12', {k:round(r[k],2) for k in ['paid','billings','revenue','cost','profit','gross_margin','margin','cumulative']},'first profitable month',next((r['month'] for r in rows if r['profit']>=0),None),'annual revenue',round(sum(x['revenue'] for x in rows)),'peak operating funding',round(-min(x['cumulative'] for x in rows)))
print('BASE MONTHS')
for r in out['months']['Base']: print(r['month'],r['trials'],r['new'],r['paid'],*[round(r[k]) for k in ['billings','revenue','cost','profit']],str(round(r['margin']*100,1))+'%')
print('BASE M12 BREAKDOWN',json.dumps(out['months']['Base'][-1],indent=2))
print('PRICE SENSITIVITY SAME FUNNEL')
for p in [299,399,499,599]:
 r=calculate('Base',p)[-1];print(p,round(r['profit']),round(r['margin']*100,1))
# Mature account base, new buyers only replace churn at 80% renewal and 5% trial conversion.
def mature(p, cac=500):
 new=p*.2;t=new/.05
 bill=p*399;net=bill*.98/1.13;fees=bill*.98*.042;nodes=max(6,ceil(p/250));relay=nodes*24*150.58
 costs=fees+relay+20*p+t+100*150.58+150000+floor(p/2000)*75000+new*cac+10000
 return net-costs*1.1
print('STEADY BREAK EVEN',next(p for p in range(1,5000) if mature(p)>=0))
print('UNIT',399*.98/1.13,399*.98*.042,399*.98/1.13-399*.98*.042-20)
print('MATURE',[(p,round(mature(p))) for p in [100,300,500,1000,1500,3000]])
