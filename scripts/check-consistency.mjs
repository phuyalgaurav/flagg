import assert from 'node:assert/strict';import fs from 'node:fs';import vm from 'node:vm';
const root=new URL('../',import.meta.url);const contract=JSON.parse(fs.readFileSync(new URL('docs/product/contract.json',root)));
const src=['contract','system','mobile','desktop','website','appearance','access','polish','product-ui','consistency'].map(n=>fs.readFileSync(new URL(`docs/design/src/${n}.js`,root),'utf8')).join('\n');
const boards=vm.runInNewContext(src+'\ngetDesignBoards()');const get=n=>{const b=boards.find(b=>b.name===n);assert(b,'Missing '+n);return b;};const flat=items=>items.flatMap(n=>[n,...flat(n.items||[])]);
for(const b of boards){
 if(b.auto&&/Measuring|Comparing paths|Free measuring/i.test(b.name))assert(b.auto.ms>=5000,'Route comparison contradicts the five-second minimum');
 const text=flat(b.items).filter(i=>i.value).map(i=>i.value).join(' ');
 assert(!/NPR 399|6 months|6-month|6 MONTHS|\bIce\b/.test(text),'Stale product copy: '+b.name);
 const controls=b.items.filter(i=>i.type==='unit'&&i.to);
 for(let i=0;i<controls.length;i++)for(let j=i+1;j<controls.length;j++){
  const a=controls[i],c=controls[j],w=Math.min(a.x+a.w,c.x+c.w)-Math.max(a.x,c.x),h=Math.min(a.y+a.h,c.y+c.h)-Math.max(a.y,c.y);
  assert(!(w>4&&h>4&&a.to!==c.to),'Competing actions: '+b.name+' / '+a.name+' / '+c.name);
 }
 if(b.section.startsWith('Mobile')&&/ · Optimized(?: ·|$)/.test(b.name))assert(!text.includes('Connected'),'Ready screen claims connected');
}
for(const [prefix,games] of [['Desktop / ',['VALORANT','Counter-Strike 2','Dota 2']],['iOS · ',['PUBG MOBILE','Free Fire','Mobile Legends','Call of Duty: Mobile']],['Android · ',['PUBG MOBILE','Free Fire','Mobile Legends','Call of Duty: Mobile']]]){
 for(const [i,g]of games.entries()){
  const suffix=i?' · '+g:'';const ready=get(prefix+(prefix.startsWith('Desktop')?'Optimized and ready':'Optimized')+suffix);
  assert(ready.items.some(n=>n.to===prefix+'Live session'+suffix),'Start loses selected game '+g);
  assert(get(prefix+'Route details'+suffix).items.some(n=>n.value?.includes(g)),'Detail loses selected game '+g);
  assert(get(prefix+'Play hub'+suffix).items.some(n=>n.name==='Optimize & play'&&n.to===prefix+(prefix.startsWith('Desktop')?'Windows setup':'Connection permission')+suffix),'Hub starts wrong game '+g);
  if(i)assert(get(prefix+'Game detail'+suffix).items.some(n=>n.name===g+' artwork'),'Artwork loses selected game '+g);
 }
 const low=get(prefix+'Free time almost used').items.find(n=>n.name==='Disconnect');assert.equal(low.to,prefix+'Free time paused · 5 minutes');
 assert(!flat(get(low.to).items).some(n=>n.value?.includes('59 minutes')));
 const midnight=get(prefix+'Theme studio · Midnight');assert.equal(midnight.items.find(n=>n.name==='Apply appearance').to,prefix+'Theme applied · Midnight');
 assert.equal(get(prefix+'Theme applied · Midnight').items.find(n=>n.name==='Back to games').to,prefix+'Play hub · Midnight');
}
const canvas=fs.readFileSync(new URL('docs/design/src/canvas.js',root),'utf8');
const groups=vm.runInNewContext(canvas+'\norganizeGroups',{})(boards);assert.equal(groups.reduce((n,[,b])=>n+b.length,0),boards.length,'Figma organizer drops frames');
assert.deepEqual(JSON.parse(fs.readFileSync(new URL('web/src/lib/product-contract.json',root))),contract);
assert.deepEqual(JSON.parse(fs.readFileSync(new URL('backend/platform_api/product-contract.json',root))),contract);
const specRoot=new URL('docs/specifications/production-v4/',root);
const spec=JSON.parse(fs.readFileSync(new URL('manifest.json',specRoot)));
assert.equal(spec.productContractVersion,contract.version);
for(const filename of spec.documents){
 const tex=fs.readFileSync(new URL(filename+'.tex',specRoot),'utf8');
 assert(tex.includes('v'+spec.version));assert(!tex.includes('NPR 399'));
}
const uiSpec=fs.readFileSync(new URL('06-UI-UX.tex',specRoot),'utf8');
assert(uiSpec.includes('Real imagery is a release requirement'));
const master=fs.readFileSync(new URL('docs/specifications/main.tex',root),'utf8');
assert(master.includes('Django destination reader')&&master.includes('Real imagery is a release requirement'));
const figmaPlugin = fs.readFileSync(new URL('docs/design/figma-plugin/code.js', root), 'utf8');
const notices = [];
const windowsPage = {
  name: '03 · Windows app',
  async loadAsync() {},
  children: ['Windows components', '01 · Entry and Home'].map(name => ({ type: 'SECTION', name })),
};
const figma = {
  command: 'import',
  root: { children: [windowsPage] },
  closePlugin(message) { notices.push(message); },
};
await vm.runInNewContext(figmaPlugin, { figma });
assert.equal(notices.length, 1);
assert.match(notices[0], /contains the current Windows design/);
console.log(`Cross-document/UI contract checked: ${boards.length} screens, no stale prices/terms, no overlapping actions, correct game/low-balance/theme transitions, and all native Figma groups retained.`);
