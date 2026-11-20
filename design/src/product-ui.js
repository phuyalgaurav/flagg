// Expanded full-product surfaces. All stateful examples are explicitly illustrative.
function drawProductUI(d) {
 const {c,board,box,text,line,poly,shape,pill,button,logo,gameArt,tile}=d;
 const configs=[['Desktop · Windows','Desktop / ',true],['Mobile · iOS','iOS · ',false],['Mobile · Android','Android · ',false]];
 const added=[];
 const get=n=>d.boards.find(a=>a.name===n);
 const hot=(a,x,y,w,h,name,to)=>a.items.push({type:'unit',role:'Navigation',name,x,y,w,h,to,items:[]});
 function eyebrow(a,x,y,s,color=c.accent){text(a,x,y,s.toUpperCase(),10,color,{mono:true,weight:600});}
 function metric(a,x,y,w,label,value,foot,color=c.ink){box(a,x,y,w,102,c.panel,{stroke:c.line,r:8});eyebrow(a,x+15,y+14,label,c.muted);text(a,x+14,y+32,value,36,color,{weight:750});text(a,x+15,y+79,foot,10,c.muted,{w:w-28});}
 function chart(a,x,y,w,h){
  box(a,x,y,w,h,c.dark,{r:8,stroke:c.line});
  eyebrow(a,x+16,y+15,'ROUND-TRIP TIME · EXAMPLE',c.muted);
  [0,1,2].forEach(i=>line(a,x+16,y+48+i*24,x+w-16,y+48+i*24,'#25292E'));
  const paths=[[24,31,18,42,20,25,19,44,28,21,24,31,20,25,24],[64,67,63,65,68,66,64,70,66,69,65,68,66,67,65]];
  paths.forEach((p,k)=>poly(a,p.map((v,i)=>[x+18+i*(w-36)/(p.length-1),y+38+v]),k?c.accent:'#767D88',k?2.3:1.5));
  text(a,x+16,y+h-28,'Direct',11,c.muted);text(a,x+87,y+h-28,'Via Flagg',11,c.accent);text(a,x+w-91,y+h-28,'Last 30 sec',10,c.muted);
 }
 function poster(a,x,y,w,h,game,to,tag){gameArt(a,x,y,w,h,game);box(a,x,y+h-56,w,56,'#090B0EF0',{r:0});text(a,x+13,y+h-47,game,game.length>18?14:19,c.ink,{weight:700,w:w-26});text(a,x+13,y+h-21,tag||'View game',10,c.muted,{w:w-26});hot(a,x,y,w,h,game,to);}
 for(const [section,prefix,desktop] of configs){
  const W=desktop?1280:390,H=desktop?840:932;
  const name=s=>prefix+s;
  const game=desktop?'VALORANT':'PUBG MOBILE';
  const pick=desktop?'Game picker':'Pick a game';
  const account=desktop?'Account and settings':'Account';
  const oldReady=desktop?'Optimized and ready':'Optimized';
  const permission=desktop?'Windows setup':'Connection permission';
  const supported=desktop?['VALORANT','Counter-Strike 2','Dota 2']:['PUBG MOBILE','Free Fire','Mobile Legends','Call of Duty: Mobile'];
  const x=desktop?228:24,w=desktop?1016:342,top=desktop?169:221;
  function screen(step,title,sub,group='Game discovery',active='Play'){
   const a=board(name(step),W,H,section);a.flow=group;a.revision='product-ui-4';added.push(a);
   if(desktop){
    box(a,0,0,196,H,c.dark,{r:0});line(a,196,0,196,H);logo(a,24,32);
    text(a,24,97,'YOUR SPACE',10,c.muted,{mono:true,weight:600});
    [['Play','Play hub'],['Sessions','Session report'],['Network','Network check'],['Account','Pass hub']].forEach(([label,to],i)=>{
     const yy=130+i*53;button(a,16,yy,164,label,{kind:active===label?'secondary':'ghost',h:42,to:name(to)});
     const u=a.items.at(-1);u.items[0].stroke=null;u.items[1].align='left';u.items[1].x=18;
     if(active===label){u.items[0].fill=c.raised;box(a,16,yy+10,3,22,c.accent,{r:0});}
    });
    line(a,24,666,172,666);eyebrow(a,24,691,'PASS ACTIVE');text(a,24,716,'18 days remaining',12,c.muted);
    button(a,16,756,164,'Personalize',{kind:'ghost',h:38,to:name('Theme studio')});
    text(a,228,32,'PLAY / '+(active==='Play'?'LIBRARY':active.toUpperCase()),10,c.muted,{mono:true,weight:600});
    button(a,1103,23,141,'My account',{kind:'ghost',h:35,to:name('Pass hub')});
    text(a,x,78,title,44,c.ink,{weight:800,w:w});text(a,x,135,sub,14,c.muted,{w:w});
   }else{
    text(a,26,15,'9:41',13,c.ink,{weight:700});text(a,301,15,'5G  ▰',12,c.ink,{w:65,align:'right'});logo(a,24,53);
    button(a,278,51,88,'My pass',{kind:'ghost',h:35,to:name('Pass hub')});
    eyebrow(a,24,111,active==='Play'?'YOUR NEXT SESSION':active);
    text(a,24,133,({'Your next win starts here.':'Your next game.','Your pass. Your devices.':'Your account.','A little help, when needed.':'Here to help.','Your registered devices.':'Your devices.','You choose what to share.':'Your diagnostics.'})[title]||title,title.length>18?28:34,c.ink,{weight:800,w:342});text(a,24,182,sub,13,c.muted,{w:342});
    line(a,0,861,390,861);
    [['Play','Play hub'],['Sessions','Session report'],['Network','Network check'],['Account','Pass hub']].forEach(([label,to],i)=>{
     button(a,8+i*95,872,88,label,{kind:'ghost',h:33,to:name(to)});const u=a.items.at(-1);u.items[0].stroke=null;
     if(label===active){u.items[1].fill=c.accent;box(u,32,32,24,2,c.accent,{r:1});}
    });box(a,124,921,142,4,c.muted,{r:2});
   }return a;
  }
  let a=screen('Play hub','Your next win starts here.','Pick a game. We’ll compare the available routes.');
  if(desktop){
   gameArt(a,x,top,w,235,game);box(a,x,top+115,w,120,'#0A0D11E8',{r:0});
   eyebrow(a,x+24,top+133,'LAST PLAYED');text(a,x+22,top+151,game,43,c.ink,{weight:800});
   text(a,x+24,top+205,'Singapore · Automatic route selection',13,c.muted);
   button(a,x+w-245,top+161,219,'Optimize & play',{h:48,to:name(permission)});
   eyebrow(a,x,435,'YOUR LIBRARY',c.muted);
   button(a,x+w-155,424,155,'Browse games  ↗',{kind:'ghost',h:30,to:name('Browse games')});
   supported.forEach((g,i)=>poster(a,x+i*343,475,330,209,g,i?name(pick+' · '+g):name('Game detail'),i?'Supported · View game':'Last played · View game'));
   box(a,x,712,w,79,c.panel,{stroke:c.line});text(a,x+18,729,'Make this your setup.',20,c.ink,{weight:700});text(a,x+18,760,'Themes, density and reduced motion.',12,c.muted);button(a,x+w-197,731,177,'Open theme studio',{kind:'secondary',h:40,to:name('Theme studio')});
  }else{
   gameArt(a,x,top,w,175,game);box(a,x,top+104,w,71,'#080B0DEB',{r:0});eyebrow(a,x+13,top+115,'LAST PLAYED');text(a,x+12,top+134,game,26,c.ink,{weight:800});
   eyebrow(a,x,421,'YOUR LIBRARY',c.muted);button(a,260,410,106,'Browse all',{kind:'ghost',h:29,to:name('Browse games')});
   supported.forEach((g,i)=>poster(a,x+(i%2)*177,453+Math.floor(i/2)*148,165,135,g,i?name(pick+' · '+g):name('Game detail'),'View game  ↗'));
   button(a,x,777,w,'Optimize & play',{h:52,to:name(permission)});
  }
  a=screen('Browse games','Find your next game.','Supported games, clear routing scope.');
  box(a,x,top,w,44,c.panel,{stroke:c.line});text(a,x+16,top+14,'Search games',13,c.muted);hot(a,x,top,w,44,'Search games',name('Search games'));
  button(a,x,top+60,104,'All games',{h:31,to:name('Browse games')});button(a,x+114,top+60,104,'Favorites',{kind:'secondary',h:31,to:name('Favorite games')});
  supported.forEach((g,i)=>poster(a,x+(desktop?i%3:i%2)*(desktop?343:177),top+114+Math.floor(i/(desktop?3:2))*(desktop?234:163),desktop?330:165,desktop?213:149,g,i?name(pick+' · '+g):name('Game detail'),prefix.startsWith('iOS')?'Destination-scoped':'Selected-game routing'));
  a=screen('Favorite games','Your regular rotation.','One place for the games you come back to.');
  poster(a,x,top,desktop?480:w,desktop?300:230,game,name('Game detail'),'Favorite · Route ready to check');
  button(a,x,top+(desktop?328:252),desktop?480:w,'Browse all supported games',{kind:'secondary',to:name('Browse games')});
  a=screen('Search games','Search the library.','Example search: '+(desktop?'VAL':'PUBG'));
  box(a,x,top,w,48,c.raised,{stroke:c.accent});text(a,x+17,top+15,desktop?'VAL':'PUBG',15,c.ink,{weight:600});
  tile(a,x,top+75,w,80,game,'Supported · View routing details',{to:name('Game detail')});button(a,x,top+184,desktop?300:w,'Try an unmatched search',{kind:'secondary',to:name('No search results')});
  a=screen('No search results','No matches yet.','Try another title or check the supported catalog.');
  box(a,x,top,w,48,c.panel,{stroke:c.line});text(a,x+17,top+15,'Unknown game',15,c.muted);text(a,x,top+105,'Your game isn’t listed?',28,c.ink,{weight:750,w:w});text(a,x,top+152,'We only enable routing for reviewed game profiles.',14,c.muted,{w:w});button(a,x,top+232,desktop?340:w,'Browse supported games',{to:name('Browse games')});button(a,x,top+290,desktop?340:w,'Request a game',{kind:'secondary',to:name('Support hub')});
  a=screen('Game detail',game,'Your game, with the routing scope made clear.');
  gameArt(a,x,top,desktop?590:w,desktop?260:164,game);
  const dx=desktop?850:x,dy=desktop?top:410,dw=desktop?394:w;
  eyebrow(a,dx,dy,'SERVER REGION');text(a,dx,dy+27,'Singapore',29,c.ink,{weight:750});button(a,dx,dy+80,dw,'Automatic · Change region',{kind:'secondary',to:name('Choose region')});
  text(a,dx,dy+149,prefix.startsWith('iOS')?'Routes approved game destinations. Shared endpoints may be unsupported.':'Routes the selected game profile. Other app traffic stays on your normal connection.',13,c.muted,{w:dw});
  pill(a,dx,dy+221,'Check before you connect',{w:235});
  button(a,desktop?x:24,desktop?top+440:733,desktop?590:w,'Optimize & play',{h:52,to:name(permission)});
  button(a,desktop?850:24,desktop?top+440:796,desktop?394:w,'How routing works',{kind:'secondary',h:42,to:name('Routing scope')});
  a=screen('Choose region','Let the route decide.','Automatic compares eligible paths before you play.');
  [['Automatic','Recommended · Compare eligible regions'],['Singapore','SG relay · Availability checked before connecting'],['India','India relay · May change your game connection']].forEach(([h,b],i)=>{
   const yy=top+i*105;box(a,x,yy,w,90,i?c.panel:c.soft,{stroke:i?c.line:c.accent});text(a,x+17,yy+15,h,20,c.ink,{weight:700});text(a,x+17,yy+49,b,12,c.muted,{w:w-35});hot(a,x,yy,w,90,h,name(i===2?'India unavailable':'Game detail'));
  });text(a,x,top+346,'Region preference does not move the game server.',13,c.muted,{w:w});
  a=screen('India unavailable','India is unavailable.','Choose another eligible region or play directly.','Support and recovery','Network');
  pill(a,x,top,'No route enabled',{color:c.amber,w:194});text(a,x,top+73,'No optimized connection was started. Your normal connection stays available.',16,c.muted,{w:w});button(a,x,top+187,desktop?400:w,'Choose another region',{to:name('Choose region')});button(a,x,top+246,desktop?400:w,'Back to games',{kind:'secondary',to:name('Play hub')});
  a=screen('Routing scope','Know what connects.','A game picker should never hide the network scope.');
  const scope=[['What Flagg can do','Compare supported routes and keep the best verified option.'],['What changes','Selected traffic leaves through Singapore or India while connected.'],['What stays honest',prefix.startsWith('iOS')?'iOS uses approved destination routes, not arbitrary per-app filtering.':'Game and network compatibility are checked before routing.'],['When direct wins','Use your normal connection. No free time is consumed.']];
  scope.forEach(([h,b],i)=>{const yy=top+i*(desktop?110:133);eyebrow(a,x,yy,'0'+(i+1));text(a,x+35,yy,h,18,c.ink,{weight:700});text(a,x+35,yy+33,b,13,c.muted,{w:w-40});line(a,x,yy+(desktop?88:110),x+w,yy+(desktop?88:110));});
  a=screen('Live session','You’re connected.','Example session · '+game,'Session control','Sessions');
  const mw=desktop?Math.floor((w-32)/3):106;
  [['VIA FLAGG','58 ms','Measured RTT',c.accent],['JITTER','3 ms','Successive RTT',c.ink],['PACKET LOSS','0.0%','Latest test',c.ink]].forEach(([h,v,f,color],i)=>metric(a,x+i*(mw+(desktop?16:12)),top,mw,h,v,f,color));
  chart(a,x,top+124,w,desktop?206:157);
  const yy=top+(desktop?357:305);
  box(a,x,yy,w,desktop?91:131,c.panel,{stroke:c.line});eyebrow(a,x+15,yy+15,'ACTIVE ROUTE');text(a,x+15,yy+40,'Singapore relay',21,c.ink,{weight:700});text(a,x+15,yy+75,'12:48 connected · Last checked just now',11,c.muted,{w:w-30});
  button(a,x,desktop?top+482:733,desktop?310:165,'Disconnect',{kind:'secondary',h:49,to:name('Session report')});button(a,desktop?x+326:x+177,desktop?top+482:733,desktop?310:165,'Route details',{h:49,to:name('Route details')});
  if(desktop)button(a,x+652,top+482,364,'Compact view',{kind:'ghost',h:49,to:name('Compact session')});
  a=screen('Route details','The path you’re using.','Example route · No hidden performance claims.','Session control','Network');
  const rowH=desktop?104:124;
  [['YOUR DEVICE','Normal internet access'],['SINGAPORE RELAY','Encrypted device-to-relay transport'],['GAME DESTINATION',game+' · Approved profile']].forEach(([h,b],i)=>{
   const yy=top+i*rowH;box(a,x+3,yy+4,20,20,i===1?c.accent:c.raised,{r:10,stroke:c.line});if(i<2)line(a,x+13,yy+26,x+13,yy+rowH,c.line,2);eyebrow(a,x+48,yy+1,h,c.muted);text(a,x+48,yy+30,b,desktop?19:15,c.ink,{w:w-55,weight:600});
  });text(a,x,top+3*rowH+17,'Changing relay can interrupt the match. Recheck between games.',13,c.muted,{w:w});button(a,x,desktop?top+460:779,desktop?400:w,'Back to session',{to:name('Live session')});
  a=screen('Network check','A clearer connection.','Check the path before changing your setup.','Network diagnostics','Network');
  [['Internet access','Available',c.green],['Connection permission','Allowed',c.green],['Singapore relay','Reachable · 58 ms sample',c.accent],['India relay','Reachable · 72 ms sample',c.muted],['Game profile','Current',c.green]].forEach(([h,b,color],i)=>{
   const yy=top+i*83;line(a,x,yy+70,x+w,yy+70);text(a,x,yy+10,h,17,c.ink,{weight:600,w:desktop?500:w});text(a,desktop?x+560:x,desktop?yy+10:yy+40,b,12,color,{w:desktop?450:w,align:desktop?'right':'left'});
  });button(a,x,desktop?top+467:779,desktop?400:w,'Troubleshoot a connection',{to:name('Connection help')});
  a=screen('Connection help','Let’s find the cause.','Your game can keep using its normal connection.','Support and recovery','Network');
  [['Another VPN is active','Disconnect the other VPN before starting Flagg.'],['Your connection changed','Recheck after switching Wi-Fi or mobile data.'],['The relay is unavailable','Try direct play, or check another eligible region.'],['Ping didn’t improve','Direct may already be the better measured path.']].forEach(([h,b],i)=>{
   const yy=top+i*122;text(a,x,yy,h,19,c.ink,{weight:700,w:w});text(a,x,yy+38,b,13,c.muted,{w:w});line(a,x,yy+98,x+w,yy+98);
  });
  a=screen('Session report','Your match, in context.','Example report · Comparable measurements only.','Session control','Sessions');
  metric(a,x,top,desktop?492:165,'DIRECT','84 ms','Sample median');metric(a,desktop?x+516:x+177,top,desktop?500:165,'VIA FLAGG','58 ms','Sample median',c.accent);
  chart(a,x,top+124,w,180);
  text(a,x,top+334,game+' · Singapore',24,c.ink,{weight:750,w:w});text(a,x,top+373,'12 min 48 sec optimized · No free time used (paid pass)',12,c.muted,{w:w});text(a,x,top+417,'This result describes this session’s sample. Your next route may differ.',13,c.muted,{w:w});button(a,x,desktop?top+493:779,desktop?400:w,'Back to games',{to:name('Play hub')});
  a=screen('Pass hub','Your pass. Your devices.','One account keeps your access together.','Pass and devices','Account');
  box(a,x,top,desktop?600:w,211,'#222B1C',{stroke:'#546C34'});eyebrow(a,x+20,top+21,'FLAGG / MONTHLY PASS');text(a,x+18,top+55,'18 days left.',43,c.ink,{weight:800,w:w-38});text(a,x+20,top+116,'Active on this account · Example',13,c.muted);text(a,x+20,top+165,'Free balance saved: 60 minutes',12,c.accent);
  const rows=[['Devices','2 of 3 registered','Devices hub'],['Orders & receipts','View your purchase history',account],['Appearance','Make it match your setup','Theme studio'],['Support','Check first, share only what you choose','Support hub']];
  rows.forEach(([h,b,to],i)=>{const yy=desktop?top+i*102:top+237+i*87,xx=desktop?860:x,ww=desktop?384:w;box(a,xx,yy,ww,desktop?87:74,c.panel,{stroke:c.line});text(a,xx+14,yy+12,h,17,c.ink,{weight:650});text(a,xx+14,yy+42,b,11,c.muted,{w:ww-28});hot(a,xx,yy,ww,desktop?87:74,h,name(to));});
  if(desktop)button(a,x,top+248,600,'Manage prepaid access',{kind:'secondary',to:name('Continue on the website')});
  a=screen('Devices hub','Your registered devices.','One optimized session at a time.','Pass and devices','Account');
  [['Windows PC','Last seen today · '+(desktop?'This device':'Not connected')],['Mobile phone','Last seen today · '+(desktop?'Not connected':'This device')]].forEach(([h,b],i)=>{const yy=top+i*126;box(a,x,yy,w,105,c.panel,{stroke:c.line});text(a,x+17,yy+15,h,21,c.ink,{weight:700});text(a,x+17,yy+54,b,12,c.muted);button(a,x+w-107,yy+14,90,'Review',{kind:'ghost',h:34,to:name('Device review')});});
  text(a,x,top+283,'2 of 3 slots used',14,c.muted);text(a,x,top+329,'Removing a device ends its optimized route. It can be registered again later.',13,c.muted,{w:w});
  a=screen('Device review','Remove this device?','Review before changing device access.','Pass and devices','Account');
  box(a,x,top,w,130,c.panel,{stroke:c.line});text(a,x+18,top+20,'Other registered device',23,c.ink,{weight:700,w:w-36});text(a,x+18,top+65,'Removing it signs it out of routing access and ends any active route.',13,c.muted,{w:w-36});button(a,x,top+182,desktop?400:w,'Remove device',{kind:'danger',to:name('Device removed')});button(a,x,top+241,desktop?400:w,'Keep device',{kind:'secondary',to:name('Devices hub')});
  a=screen('Device removed','Device removed.','Your other devices keep their existing access.','Pass and devices','Account');pill(a,x,top,'Device access revoked',{color:c.green,w:226});text(a,x,top+69,'1 of 3 slots used',31,c.ink,{weight:750,w:w});button(a,x,top+153,desktop?400:w,'Back to my account',{to:name('Pass hub')});
  for(const mode of ['Theme studio','Theme studio · Ice','Theme studio · Accessible']){
   a=screen(mode,'Make it your setup.','Preview the look before applying it.','Theme studio','Account');
   const accent=mode.endsWith('Ice')?'#8BDAFF':c.accent;const accessible=mode.endsWith('Accessible');
   eyebrow(a,x,top,'COLOR PRESET',c.muted);
   ['Night Shift','Ice','Ember','Arcade'].forEach((s,i)=>{
    const xx=x+(i%2)*(desktop?258:177),yy=top+30+Math.floor(i/2)*78,ww=desktop?244:165;
    box(a,xx,yy,ww,64,c.panel,{stroke:(s==='Ice'&&mode.endsWith('Ice'))||(s==='Night Shift'&&!mode.endsWith('Ice'))?accent:c.line});box(a,xx+12,yy+14,23,23,[c.accent,'#8BDAFF','#FFAC72','#D0A7FF'][i],{r:5});text(a,xx+46,yy+17,s,13,c.ink,{weight:600});
    hot(a,xx,yy,ww,64,s,s==='Ice'?name('Theme studio · Ice'):s==='Night Shift'?name('Theme studio'):prefix+'Appearance · '+s);
   });
   const fy=top+208;eyebrow(a,x,fy,'CUSTOM ACCENT',c.muted);box(a,x,fy+26,desktop?502:w,44,c.panel,{stroke:c.line});box(a,x+12,fy+37,20,20,accent,{r:4});text(a,x+45,fy+39,accent,13,c.ink,{mono:true});hot(a,x,fy+26,desktop?502:w,44,'Edit custom colors',prefix+'Appearance · Custom');
   const py=desktop?top:top+392,px=desktop?790:x,pw=desktop?454:w;
   box(a,px,py,pw,desktop?341:155,c.raised,{stroke:c.line});eyebrow(a,px+16,py+15,'LIVE PREVIEW',c.muted);text(a,px+16,py+49,game,26,c.ink,{weight:750});text(a,px+16,py+89,'58 ms · Example route',13,accent);box(a,px+pw-122,py+63,105,42,accent);text(a,px+pw-122,py+76,'Play',14,c.dark,{weight:700,w:105,align:'center'});
   if(desktop){gameArt(a,px+16,py+143,pw-32,175,game);}
   button(a,x,fy+91,desktop?502:w,accessible?'Reduced motion · On':'Reduced motion · Off',{kind:'secondary',to:name(accessible?'Theme studio':'Theme studio · Accessible')});
   button(a,x,desktop?top+468:779,desktop?502:w,'Apply appearance',{to:name('Theme applied')});
  }
  a=screen('Theme applied','All yours.','Your appearance preference has been saved.','Theme studio','Account');pill(a,x,top,'Appearance saved',{color:c.green,w:194});text(a,x,top+76,'Your next session, your style.',31,c.ink,{weight:750,w:w});button(a,x,top+175,desktop?400:w,'Back to games',{to:name('Play hub')});
  a=screen('Support hub','A little help, when needed.','Start with a check. Share diagnostics only by choice.','Support and recovery','Account');
  [['Check my connection','Review permission, reachability and eligible relays.','Network check'],['Troubleshoot a session','Find the cause before changing settings.','Connection help'],['Preview diagnostics','See exactly what a support export includes.','Diagnostics preview']].forEach(([h,b,to],i)=>{const yy=top+i*151;box(a,x,yy,w,130,c.panel,{stroke:c.line});text(a,x+17,yy+15,h,23,c.ink,{weight:700,w:w-34});text(a,x+17,yy+57,b,13,c.muted,{w:w-34});hot(a,x,yy,w,130,h,name(to));});
  a=screen('Diagnostics preview','You choose what to share.','Preview only · Nothing has been sent.','Support and recovery','Account');
  [['Included','App version, platform, error code, relay region and aggregate test results.'],['Excluded','Passwords, tokens, private keys, packet contents and your account email.']].forEach(([h,b],i)=>{eyebrow(a,x,top+i*154,h,i?c.muted:c.accent);text(a,x,top+33+i*154,b,15,c.ink,{w:w});});
  button(a,x,top+350,desktop?400:w,'Prepare diagnostic file',{to:name('Diagnostics ready')});button(a,x,top+409,desktop?400:w,'Cancel',{kind:'secondary',to:name('Support hub')});
  a=screen('Diagnostics ready','Your report is ready.','Example export state · Nothing sent automatically.','Support and recovery','Account');box(a,x,top,w,132,c.panel,{stroke:c.line});text(a,x+17,top+20,'flagg-diagnostics.txt',22,c.ink,{weight:700,w:w-34});text(a,x+17,top+65,'Sanitized summary · Review before sharing',13,c.muted,{w:w-34});button(a,x,top+184,desktop?400:w,'Back to support',{to:name('Support hub')});
  if(desktop){
   a=board(name('Compact session'),360,480,section);a.flow='Session control';a.revision='product-ui-4';added.push(a);logo(a,22,23);pill(a,202,23,'Connected',{color:c.green,w:134});gameArt(a,22,82,316,146,game);text(a,22,249,'58 ms',60,c.accent,{weight:800});text(a,22,323,'Singapore · Example RTT',13,c.muted);button(a,22,376,316,'Open full session',{to:name('Live session')});button(a,22,431,316,'Disconnect',{kind:'secondary',h:34,to:name('Session report')});
  }

  const updatedMap=new Map([['Devices hub','Devices hub · Updated'],['Pass hub','Pass hub · Updated']].map(([k,v])=>[name(k),name(v)]));
  for(const [from,to] of updatedMap){
   const src=get(from),clone=board(to,W,H,section);clone.flow='Pass and devices';clone.revision='product-ui-4';clone.items=JSON.parse(JSON.stringify(src.items));added.push(clone);
   clone.items.forEach(n=>{if(n.to&&updatedMap.has(n.to))n.to=updatedMap.get(n.to);if(n.type==='text')n.value=n.value.replace('2 of 3','1 of 3');});
   if(from.endsWith('Devices hub'))clone.items=clone.items.filter(n=>!(n.y>=top+126&&n.y<top+231));
  }
  const removed=get(name('Device removed'));removed.items.find(n=>n.name==='Back to my account').to=name('Pass hub · Updated');
  // Promote expanded surfaces into established navigation without bypassing first-run access gates.
  const original=get(name(pick));const hub=get(name('Play hub'));original.items=JSON.parse(JSON.stringify(hub.items));original.w=hub.w;original.h=hub.h;original.revision='product-ui-4';
  const oldAccount=get(name(account));if(oldAccount)button(oldAccount,desktop?259:24,desktop?588:685,desktop?388:342,'Open account hub',{kind:'secondary',h:44,to:name('Pass hub')});

 }

 // Responsive sales and customer portal extensions.
 for(const mobile of [false,true]){
  const section='Website · '+(mobile?'Phone':'Desktop'),prefix='Website · '+(mobile?'Phone':'Desktop')+' · ';
  const W=mobile?390:1440,x=mobile?24:88,w=W-x*2;
  const home=mobile?'07 Website · Phone · Home':'01 Website · Desktop · Home';
  const plans=mobile?'08 Website · Phone · Pricing':'02 Website · Desktop · Pricing & downloads';
  const signin=mobile?'09 Website · Phone · Google sign-in':'03 Website · Desktop · Google sign-in';
  function web(step,title,desc,h=mobile?1120:1080){
   const a=board(prefix+step,W,h,section);a.flow='Website expansion';a.revision='product-ui-4';added.push(a);
   logo(a,x,24);button(a,mobile?270:1210,19,mobile?96:142,'My account',{kind:'secondary',h:38,to:prefix+'Account sign-in gate'});
   line(a,0,80,W,80);text(a,x,mobile?117:142, mobile&&title==='Welcome back, player.'?'Your account.':mobile&&title==='Play with a clearer path.'?'Game support.':title,mobile?(title.length>18?28:34):59,c.ink,{weight:800,w:w});text(a,x,mobile?174:224,desc,mobile?14:18,c.muted,{w:w});
   line(a,x,h-75,W-x,h-75);text(a,x,h-49,'FLAGG / YOUR NEXT SESSION',10,c.muted,{mono:true});return a;
  }
  let a=web('Supported games','Find your game.','Check platform support before you install.',mobile?1150:1070);
  const games=['VALORANT','Counter-Strike 2','Dota 2','PUBG MOBILE','Free Fire','Mobile Legends'];
  games.forEach((g,i)=>poster(a,x+(i%(mobile?2:3))*(mobile?177:428),(mobile?241:306)+Math.floor(i/(mobile?2:3))*(mobile?220:290),mobile?165:408,mobile?202:268,g,prefix+'Game support details',i<3?'Windows · Supported':'Mobile · Check device support'));
  button(a,x,mobile?934:921,mobile?w:408,'Compare prepaid passes',{to:plans});
  a=web('Game support details','Play with a clearer path.','Compatibility is checked per game and platform.',mobile?1140:1080);
  gameArt(a,x,mobile?255:311,mobile?w:720,mobile?195:294,'PUBG MOBILE');
  const dx=mobile?x:850,dy=mobile?488:311,dw=mobile?w:502;
  [['Android','Selected-package routing after VPN permission.'],['iOS','Approved destination routes; some profiles unavailable.'],['Windows','Supported PC games use approved process profiles.']].forEach(([h,b],i)=>{text(a,dx,dy+i*124,h,21,c.ink,{weight:700});text(a,dx,dy+36+i*124,b,14,c.muted,{w:dw});line(a,dx,dy+99+i*124,dx+dw,dy+99+i*124);});
  button(a,x,mobile?928:746,mobile?w:720,'See passes & downloads',{to:plans});text(a,x,mobile?991:815,'A better route depends on your game, ISP and network conditions.',12,c.muted,{w:mobile?w:720});
  const supportBase=a;
  games.forEach((g,i)=>{
   const detail=board(prefix+'Game support details · '+g,W,supportBase.h,section);detail.flow='Website expansion';detail.revision='product-ui-4';detail.items=JSON.parse(JSON.stringify(supportBase.items));added.push(detail);
   const artIndex=detail.items.findIndex(n=>n.name==='PUBG MOBILE artwork');
   const layer={items:[]};gameArt(layer,x,mobile?255:311,mobile?w:720,mobile?195:294,g);
   if(artIndex>=0)detail.items.splice(artIndex,layer.items.length,...layer.items);
   detail.items.filter(n=>n.type==='text').forEach(n=>{
    if(n.value==='Game support.'||n.value==='Play with a clearer path.')n.value=g;
    if(i<3&&n.value==='Selected-package routing after VPN permission.')n.value='This PC title is unavailable on Android.';
    if(i<3&&n.value==='Approved destination routes; some profiles unavailable.')n.value='This PC title is unavailable on iOS.';
    if(i>=3&&n.value==='Supported PC games use approved process profiles.')n.value='This mobile title is not a Windows profile.';
   });
   const gallery=get(prefix+'Supported games');const card=gallery.items.find(n=>n.role==='Navigation'&&n.name===g);card.to=detail.name;
  });

  a=web('Customer portal','Welcome back, player.','Example signed-in account · Your access in one place.',mobile?1190:1030);
  box(a,x,mobile?249:313,mobile?w:742,211,'#222B1C',{stroke:'#546C34'});eyebrow(a,x+20,mobile?271:335,'MONTHLY PASS / ACTIVE');text(a,x+18,mobile?306:369,'18 days remaining',mobile?37:49,c.ink,{weight:800,w:mobile?w-36:690});text(a,x+20,mobile?381:449,'Free hour saved · 60 minutes',13,c.accent);
  const yy=mobile?487:557;
  [['My devices','2 of 3 registered','Portal devices'],['Receipts','Payment and pass history','Portal receipts'],['Game support','Check your platform and game','Supported games']].forEach(([h,b,to],i)=>{const xx=mobile?x:x+i*428,y=mobile?yy+i*134:yy,ww=mobile?w:408;box(a,xx,y,ww,114,c.panel,{stroke:c.line});text(a,xx+18,y+17,h,24,c.ink,{weight:700});text(a,xx+18,y+60,b,13,c.muted);hot(a,xx,y,ww,114,h,prefix+to);});
  button(a,x,mobile?937:738,mobile?w:408,'Compare passes',{kind:'secondary',to:plans});button(a,mobile?x:516,mobile?995:738,mobile?w:408,'Sign in as another account',{kind:'ghost',to:signin});
  a=web('Portal devices','Your setup, together.','Registered access across your PC and phone.',mobile?970:1030);
  [['Windows PC','Last used today · Not connected'],['iPhone','Last used today · Example device']].forEach(([h,b],i)=>{const yy=(mobile?259:322)+i*132;box(a,x,yy,w,109,c.panel,{stroke:c.line});text(a,x+18,yy+18,h,24,c.ink,{weight:700});text(a,x+18,yy+63,b,13,c.muted);});
  text(a,x,mobile?564:633,'2 of 3 device slots used. One optimized session at a time.',14,c.muted,{w:w});button(a,x,mobile?725:752,mobile?w:408,'Back to my account',{to:prefix+'Customer portal'});
  a=web('Portal receipts','Every pass, accounted for.','Example receipt · Verified payments only.',mobile?1040:1060);
  box(a,x,mobile?255:320,w,mobile?289:235,c.panel,{stroke:c.line});eyebrow(a,x+20,mobile?276:344,'PAYMENT VERIFIED');text(a,x+18,mobile?315:385,'Monthly pass',32,c.ink,{weight:750});text(a,x+18,mobile?365:438,'NPR 299 · 30 days · One-time payment',15,c.muted,{w:w-36});text(a,x+18,mobile?415:478,'Khalti · Example order FG-2026-0142',13,c.muted,{w:w-36});
  button(a,x,mobile?599:615,mobile?w:408,'Back to my account',{to:prefix+'Customer portal'});text(a,x,mobile?677:704,'Pending wallet returns do not unlock a pass. We verify payment with the provider first.',14,c.muted,{w:mobile?w:810});
  // Wire new pages into both existing sales home layouts.
  const old=get(home);button(old,mobile?20:920,mobile?874:935,mobile?350:432,'Browse supported games',{kind:'secondary',h:43,to:prefix+'Supported games'});
 }
 // Put the new component vocabulary on the system page for handoff.
 let a=board('Expanded product components',1360,900,'Design system');a.flow='Foundations';a.revision='product-ui-4';logo(a,48,34);text(a,48,111,'A complete play experience.',54,c.ink,{weight:800});text(a,48,186,'Discovery · Route control · Account access · Personalization · Recovery',17,c.muted);
 metric(a,48,252,292,'MEASURED RTT','58 ms','Example · Relay path',c.accent);metric(a,356,252,292,'DIRECT RTT','84 ms','Example · Same test');metric(a,664,252,292,'FREE BALANCE','59m','Account-wide · One allowance');
 chart(a,48,391,600,225);tile(a,686,391,620,92,'VALORANT','Singapore · Selected game',{selected:true});pill(a,686,507,'Direct is best',{w:157});pill(a,864,507,'Needs attention',{w:157,color:c.amber});pill(a,1041,507,'Connected',{w:157,color:c.green});
 ['Night Shift','Ice','Ember','Arcade'].forEach((s,i)=>{box(a,48+i*322,671,306,120,c.panel,{stroke:c.line});box(a,65+i*322,689,40,30,[c.accent,'#8BDAFF','#FFAC72','#D0A7FF'][i]);text(a,65+i*322,744,s,19,c.ink,{weight:650});});
 return added;
}
