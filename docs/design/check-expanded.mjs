import assert from 'node:assert/strict';import fs from 'node:fs';import vm from 'node:vm';
const sources=['contract','system','mobile','desktop','website','appearance','access','polish','product-ui','consistency'].map(n=>fs.readFileSync(new URL('src/'+n+'.js',import.meta.url),'utf8')).join('\n');
const boards=vm.runInNewContext(sources+'\ngetDesignBoards()');const get=n=>{const b=boards.find(b=>b.name===n);assert(b,'Missing '+n);return b;};
const flat=a=>a.flatMap(n=>[n,...flat(n.items||[])]);
for(const b of boards){for(const n of flat(b.items)){if(n.to)assert.equal(get(n.to).section,b.section,'Cross-platform navigation: '+b.name);if(n.type==='unit')assert(n.x>=0&&n.y>=0&&n.x+n.w<=b.w+1&&n.y+n.h<=b.h+1,'Control outside screen: '+b.name+' '+n.name);}}
for(const prefix of ['Desktop / ','iOS · ','Android · ']){
 for(const step of ['Play hub','Browse games','Favorite games','Search games','No search results','Game detail','Choose region','India unavailable','Live session','Session report','Network check','Route details','Pass hub','Devices hub','Device review','Device removed','Theme studio','Theme studio · Midnight','Theme studio · Accessible','Theme applied','Support hub','Diagnostics preview','Diagnostics ready'])assert(get(prefix+step));
 const gone=get(prefix+'Device removed');assert(gone.items.some(n=>n.to===prefix+'Pass hub · Updated'));
 const updated=get(prefix+'Pass hub · Updated');assert(updated.items.some(n=>n.to===prefix+'Devices hub · Updated'));
 assert(get(prefix+'Devices hub · Updated').items.some(n=>n.value==='1 of 3 slots used'));
 const ready=get(prefix+'Live session');assert(ready.items.some(n=>n.name==='Disconnect'&&n.to===prefix+'Session report'));
 assert(get(prefix+'Choose region').items.some(n=>n.name==='India'&&n.to===prefix+'India unavailable'));
 assert(get(prefix+'Diagnostics preview').items.some(n=>n.name==='Cancel'&&n.to===prefix+'Support hub'));
 // Free allowance and canceled purchase recovery from the previous full flow stay intact.
 assert(get(prefix+'Free time used'));assert(get(prefix+'Free game picker'));
}
for(const device of ['Desktop','Phone']){
 const prefix='Website · '+device+' · ';
 for(const game of ['VALORANT','Counter-Strike 2','Dota 2','PUBG MOBILE','Free Fire','Mobile Legends']){
  assert(get(prefix+'Supported games').items.some(n=>n.name===game&&n.to===prefix+'Game support details · '+game));
  assert(get(prefix+'Game support details · '+game).items.some(n=>n.name===game+' artwork'));
 }
 const portal=get(prefix+'Customer portal');assert(portal.items.some(n=>n.name==='My account'&&n.to===prefix+'Account sign-in gate'));
}
console.log(`${boards.length} screens: navigation destinations, control bounds, session exit, region failure, diagnostics consent, device-removal counts and selected-game website details verified.`);
