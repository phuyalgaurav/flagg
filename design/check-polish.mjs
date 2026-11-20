import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import vm from 'node:vm';
const source=['contract','system','mobile','desktop','website','appearance','access','polish','product-ui','consistency'].map(n=>readFileSync(new URL(`src/${n}.js`,import.meta.url),'utf8')).join('\n');
const boards=vm.runInNewContext(source+'\ngetDesignBoards()');
const get=n=>{const a=boards.find(b=>b.name===n);assert(a,`Missing ${n}`);return a;};
const flatten=items=>items.flatMap(i=>[i,...flatten(i.items||[])]);
for(const a of boards){
  for(const item of flatten(a.items))if(item.to){assert(get(item.to));assert.equal(get(item.to).section,a.section);}
}
for(const platform of ['iOS','Android']){
  for(const state of ['Free game picker','Free game picker · Resumed balance']){
    const a=get(platform+' · '+state);
    const cards=a.items.filter(i=>i.role==='Game tile');assert.equal(cards.length,4);
    assert.equal(new Set(cards.map(i=>`${i.x},${i.y}`)).size,4);
    assert(cards.every(i=>i.to&&i.w>=165&&i.h>=140));
    const copy=flatten(a.items).filter(i=>i.type==='text').map(i=>i.value).join(' ');
    assert(copy.includes(state.includes('Resumed')?'59 min':state.includes('Free')?'60 min':'Pass active'));
    for(const i of a.items.filter(i=>i.role==='Button'))assert(i.y+i.h<=810&&i.x+i.w<=390);
  }
}
for(const device of ['Desktop','Phone']){
  const label=device==='Desktop'?'03 Website · Desktop · Google sign-in':'09 Website · Phone · Google sign-in';
  for(const [suffix,price,duration] of [['',299,'30 days'],[' · Weekly',149,'7 days'],[' · Six months',999,'180 days']]){
    const entry=get(label+suffix);
    const reached=new Set();const queue=[entry];
    while(queue.length){const a=queue.shift();if(reached.has(a.name))continue;reached.add(a.name);
      const targets=[...a.items.filter(i=>i.to).map(i=>i.to),...(a.auto?[a.auto.to]:[])];
      for(const to of targets){const b=get(to);if(/sign-in|Checkout|checkout|payment|payment|Wallet handoff/.test(b.name)&&(!suffix||b.name.endsWith(suffix)))queue.push(b);}
    }
    const checkouts=boards.filter(a=>a.section==='Website · '+device&&a.name.includes('Wallet checkout')&& (suffix?a.name.endsWith(suffix):!a.name.endsWith('Weekly')&&!a.name.endsWith('Six months')));
    assert.equal(checkouts.length,2);
    for(const a of checkouts){assert(reached.has(a.name),'Selected pass failed to reach '+a.name);const values=flatten(a.items).filter(i=>i.value).map(i=>i.value);assert(values.includes('NPR '+price));assert(values.some(v=>v.includes(duration)));}
  }
}
console.log(`${boards.length} screens: valid destinations; mobile cover-grid bounds and free balances; all six web plan selections reach both wallets with the correct total and duration.`);
