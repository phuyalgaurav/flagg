// Canonical cross-surface semantics, executed after layout construction.
function reconcileDesign(d) {
 const {c,board,button,gameArt}=d;
 const get=n=>d.boards.find(b=>b.name===n);
 const walk=(items,fn)=>items.forEach(i=>{fn(i);if(i.items)walk(i.items,fn);});
 function rename(i,value,to){i.name=value;const t=i.items?.find(n=>n.type==='text');if(t)t.value=value;if(to)i.to=to;}
 for(const b of d.boards){
  b.revision='contract-'+productContract.version+'-2026-11-29';
  if(b.auto&&/Measuring|Comparing paths|Free measuring/i.test(b.name))b.auto.ms=Math.max(5000,b.auto.ms);
  walk(b.items,i=>{
   if(i.value)i.value=i.value.replaceAll('NPR 399','NPR 299').replaceAll('6 months','180 days').replaceAll('6-month','180-day').replaceAll('6 MONTHS','180 DAYS').replaceAll('1 month','30 days').replaceAll('Ice','Midnight').replaceAll('93 ms','84 ms').replaceAll('−35 ms','−26 ms').replaceAll('nisha@example.com','player@example.com').replaceAll('Nisha','Player').replaceAll('History','Sessions');
   for(const k of ['fill','stroke','color'])if(i[k]==='#8BDAFF')i[k]='#87D8FF';
   if(i.name?.includes('Ice'))i.name=i.name.replaceAll('Ice','Midnight');
  });
  if(b.section.startsWith('Mobile')&&/Get a pass|Store confirmation|Store purchase|Purchase pending|Restore purchases/.test(b.name))walk(b.items,i=>{
   if(i.value)i.value=i.value.replace(/30-day pass/g,'Store pass').replace(/30 DAYS OF ACCESS/g,'STORE-DEFINED ACCESS').replace(/30 days/g,'the store period');
  });
  if(b.name==='07 Website · Phone · Home'){
   const browse=b.items.find(i=>i.name==='Browse supported games');if(browse){browse.x=20;browse.y=889;browse.h=43;for(const n of browse.items){if(n.type==='box')n.h=43;}}
   // Preserve the full game demo and account action; move the footer beneath both actions.
   b.h=1040;for(const i of b.items){if((i.type==='text'||i.type==='brand')&&i.y>900)i.y+=76;if(i.type==='box'&&i.y>900)i.y+=76;if(i.type==='poly'&&Math.min(...i.points.map(p=>p[1]))>=891)i.points=i.points.map(([x,y])=>[x,y+76]);}
  }
  // A link hotspot must not compete with another action under the same pixels.
  b.items=b.items.filter(i=>i.name!=='Open account hub'&&i.name!=='Open live session');
  if(/Optimized(?: ·|$)/.test(b.name)&&b.section.startsWith('Mobile')){
   walk(b.items,i=>{if(i.value==='Connected')i.value='Route ready';if(i.value==='Flagg relay · Connected')i.value='Measured relay · Not connected';});
   for(const i of b.items){if(i.name==='Disconnect')rename(i,'Back to games',b.name.split(' · ')[0]+' · Pick a game');}
  }
 }
 for(const [section,prefix,desktop] of [['Desktop · Windows','Desktop / ',true],['Mobile · iOS','iOS · ',false],['Mobile · Android','Android · ',false]]){
  const label=s=>prefix+s,defaultGame=desktop?'VALORANT':'PUBG MOBILE';
  const games=desktop?['VALORANT','Counter-Strike 2','Dota 2']:['PUBG MOBILE','Free Fire','Mobile Legends','Call of Duty: Mobile'];
  const baseSteps=['Play hub','Game detail','Choose region','India unavailable','Routing scope','Live session','Route details','Session report','Compact session'];
  // Same selected game survives start, details, disconnect and report transitions.
  for(const game of games){
   const suffix=game===defaultGame?'':' · '+game;
   const mapping=new Map(baseSteps.filter(s=>get(label(s))).map(s=>[label(s),label(s)+suffix]));
   if(suffix)for(const [from,to] of mapping){const src=get(from);const b=board(to,src.w,src.h,section);Object.assign(b,JSON.parse(JSON.stringify(src)),{name:to});b.flow='Game context · '+game;walk(b.items,i=>{if(i.value)i.value=i.value.replaceAll(defaultGame,game);if(i.to&&mapping.has(i.to))i.to=mapping.get(i.to);});}

   if(suffix)for(const [from,to] of mapping){
    const clone=get(to),base=get(from);
    if(from===label('Play hub'))clone.items=JSON.parse(JSON.stringify(base.items)).map(i=>{
     if(i.type==='text'&&i.value===defaultGame&&i.y<(desktop?475:453))i.value=game;
     if(i.to&&mapping.has(i.to)&&!(i.y>=(desktop?475:453)&&i.y<(desktop?700:736)))i.to=mapping.get(i.to);
     if(i.name==='Optimize & play')i.to=label(desktop?'Windows setup':'Connection permission')+suffix;
     return i;
    });
    function art(container){
     for(let j=container.items.length-1;j>=0;j--){const i=container.items[j];
      if(i.items)art(i);
      if(i.name===defaultGame+' artwork'&&(from!==label('Play hub')||i.y<(desktop?475:453))){
       const layer={items:[]};gameArt(layer,i.x,i.y,i.w,i.h,game);container.items.splice(j,layer.items.length,...layer.items);
      }
     }
    }art(clone);
   }
   const readyName=desktop?'Optimized and ready':'Optimized';const ready=get(label(readyName)+suffix);
   if(ready){const primary=ready.items.find(i=>i.role==='Button'&&(i.name==='Open game'||i.name.startsWith('Play ')));if(primary)rename(primary,'Optimize & play',mapping.get(label('Live session')));}
   const detail=get(mapping.get(label('Game detail')));
   if(detail){walk(detail.items,i=>{if(i.value==='SERVER REGION')i.value='RELAY PREFERENCE';if(i.value==='Singapore'&&i.size===29)i.value='Automatic';if(i.name==='Optimize & play')i.to=label(desktop?'Windows setup':'Connection permission')+suffix;});}
   const chooser=get(mapping.get(label('Choose region')));
   if(chooser)walk(chooser.items,i=>{if(i.name==='Singapore')i.to=label('Game detail · Singapore')+suffix;});
   const selected=board(label('Game detail · Singapore')+suffix,detail.w,detail.h,section);Object.assign(selected,JSON.parse(JSON.stringify(detail)),{name:selected.name});walk(selected.items,i=>{if(i.value==='Automatic')i.value='Singapore';if(i.value==='Automatic · Change region')i.value='Singapore · Change relay';});
   // Old selected-game entry points use the same layout as the expanded default.
   if(suffix){const old=get(label(desktop?'Game picker':'Pick a game')+suffix);if(old){const src=get(mapping.get(label('Play hub')));Object.assign(old,JSON.parse(JSON.stringify(src)),{name:old.name});}}
   const playing=get(label('Playing')+suffix);if(playing){const view=playing.items.find(i=>i.name==='View route details');if(view)view.to=mapping.get(label('Route details'));}
  }
  // Account navigation preserves sign out; pass management has one clear destination.
  const acct=get(label(desktop?'Account and settings':'Account'));
  if(acct)for(const i of acct.items)if(i.name==='Manage pass')i.to=label('Pass hub');
  const direct=get(label('Free direct route'));if(direct){const done=direct.items.find(i=>i.name==='Done');if(done)done.to=label('Free game picker');}
  // Warning disconnect cannot refill a depleted allowance with the 59-minute fixture.
  const low=get(label('Free time almost used'));
  const pause=get(label('Free time paused'));
  const lowPause=board(label('Free time paused · 5 minutes'),pause.w,pause.h,section);Object.assign(lowPause,JSON.parse(JSON.stringify(pause)),{name:lowPause.name});walk(lowPause.items,i=>{if(i.value)i.value=i.value.replaceAll('59 minutes','5 minutes');if(i.to===label('Free game picker · Resumed balance'))i.to=label('Free game picker · 5 minutes');});
  const picker=get(label('Free game picker · Resumed balance'));
  const lowPicker=board(label('Free game picker · 5 minutes'),picker.w,picker.h,section);Object.assign(lowPicker,JSON.parse(JSON.stringify(picker)),{name:lowPicker.name});walk(lowPicker.items,i=>{if(i.value)i.value=i.value.replaceAll('59 min','5 min').replaceAll('59m','5m');});
  const freeFamily=d.boards.filter(b=>b.section===section&&(/Free (permission|measuring|ready|playing) · /.test(b.name)||b.name===label('Free direct route')));
  const lowMap=new Map(freeFamily.map(b=>[b.name,b.name+' · Low balance']));
  for(const src of freeFamily){const clone=board(lowMap.get(src.name),src.w,src.h,section);Object.assign(clone,JSON.parse(JSON.stringify(src)),{name:clone.name});walk(clone.items,i=>{if(i.to&&lowMap.has(i.to))i.to=lowMap.get(i.to);if(i.to===label('Free time paused'))i.to=label('Free time paused · 5 minutes');if(i.to===label('Free game picker'))i.to=lowPicker.name;if(i.value)i.value=i.value.replaceAll('59m','5m');});if(clone.auto&&lowMap.has(clone.auto.to))clone.auto.to=lowMap.get(clone.auto.to);}
  walk(lowPicker.items,i=>{if(i.to&&lowMap.has(i.to))i.to=lowMap.get(i.to);});
  if(low)for(const i of low.items)if(i.name==='Disconnect')i.to=lowPause.name;
  // Theme names and applied return state agree in native design examples.
  const ice=get(label('Theme studio · Ice'));
  if(ice){ice.name=label('Theme studio · Midnight');for(const b of d.boards.filter(b=>b.section===section))walk(b.items,i=>{if(i.to===label('Theme studio · Ice'))i.to=ice.name;});
   const hub=get(label('Play hub'));const themed=board(label('Play hub · Midnight'),hub.w,hub.h,section);Object.assign(themed,JSON.parse(JSON.stringify(hub)),{name:themed.name});
   walk(themed.items,i=>{for(const k of ['fill','stroke','color'])if(i[k]===c.accent)i[k]='#87D8FF';});themed.bg='#0E1724';
   const saved=get(label('Theme applied'));const savedMid=board(label('Theme applied · Midnight'),saved.w,saved.h,section);Object.assign(savedMid,JSON.parse(JSON.stringify(saved)),{name:savedMid.name});walk(savedMid.items,i=>{if(i.to===hub.name)i.to=themed.name;});for(const i of ice.items)if(i.name==='Apply appearance')i.to=savedMid.name;
  }
 }
 // Relabel durations in action names without changing stable frame IDs.
 for(const b of d.boards)walk(b.items,i=>{if(i.role==='Button'&&i.name?.includes('Choose '))i.name=i.name.replace('1 month','30 days').replace('6 months','180 days');});
 // Update visible copy after cloning states so frame keys and prototype destinations stay stable.
 const copy = new Map([
  ["Flagg tests available routes before you play.", "Flagg looks for a faster path before you queue."],
  ["Flagg checks your route and uses the connection that performs best.", "Flagg looks for a faster way to your game server."],
  ["Choose a game to compare available routes.", "Pick a game and let Flagg check your connection."],
  ["Choose a game to check its route.", "Find your game and get ready to play."],
  ["Keep Flagg open for the connection check.", "Keep Flagg open during the check."],
  ["Testing your route", "Checking your connection"],
  ["Checking routes", "Checking connection"],
  ["Direct is best", "Connection checked"],
  ["Direct best", "Connection checked"],
  ["Direct route best", "Connection checked"],
  ["Your usual connection measured better in this check.", "Your connection is already the better option. Keep your free minutes for another match."],
  ["Direct connection selected", "Free minutes saved"],
  ["Your device can keep using its direct connection.", "You can still play over your usual connection."],
  ["Play directly", "Continue to game"],
  ["See direct-route outcome", "See another check result"],
  ["Route ready", "Flagg is ready"],
  ["Flagg relay · Connection active", "Playing with Flagg"],
  ["Route active", "Playing with Flagg"],
  ["Connection is active", "Playing with Flagg"],
  ["Return here to review the route or disconnect.", "View details or disconnect here."],
  ["Route comparison", "Connection results"],
  ["ROUTE COMPARISON", "CONNECTION RESULTS"],
  ["Free tier", "Free hour"],
  ["Start with 1 hour free", "Your first hour is free"],
  ["The optimized route is active. Your free balance is shared by all devices on this account.", "Flagg is carrying your game traffic. Your free time follows your account."],
  ["Your free hour is used", "You’ve used your free hour"],
  ["Buy a pass to use optimized routes again on devices signed in to this Flagg account.", "Ready for another match? Get a prepaid pass to keep playing with Flagg."],
  ["Use Flagg on a supported device to spend your 60 free minutes. You can also buy a pass on this website.", "Play your first hour with Flagg free on a supported device. Get a pass when you want more time."],
  ["Choose a pass for your Flagg account.", "Pick how long you want to play with Flagg."],
  ["Find a lower-ping\nroute.", "the fight."],
  ["Pick your game.", "Stay in"],
  ["GAME ROUTE OPTIMIZATION", "YOUR FIRST HOUR IS FREE"],
  ["Flagg checks your connection for a faster route to supported games.", "Flagg looks for faster paths to your game server."],
  ["See plans & downloads", "See app availability"],
  ["ROUTE DEMO", "HOW FLAGG HELPS"],
  ["Results vary by game and network.", "Example only. Results vary."],
  ["Flagg Plus", "Monthly pass"],
  ["Comparison", "Results"],
 ]);
 for (const board of d.boards) walk(board.items, item => {
  if (item.type !== 'text') return;
  if (board.section.startsWith('Mobile') && /Home/.test(board.name)) {
   if (item.value === 'Direct connection') item.value = 'No active session';
   if (item.value === 'Network performance') item.value = 'Connection history';
   if (item.value === 'Plan tiers') item.value = 'See passes';
   item.value = item.value.replace(/^Latest paired check · /, 'Connection check · ');
  }
  if (item.value === 'Optimize & play') {
   item.value = /Optimized|Ready/.test(board.name) ? 'Turn on Flagg' : 'Check connection';
  }
  if (copy.has(item.value)) item.value = copy.get(item.value);
 });

}
