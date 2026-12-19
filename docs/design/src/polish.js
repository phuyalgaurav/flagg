// Presentation pass keeps the established access and payment destinations intact.
function polishProduct(d) {
  const { c, box, text, line, logo, button, gameArt, shape, poly, pill } = d;
  function poster(a, x, y, w, h, game, selected, to, subtitle) {
    const u = { type:'unit', role:'Game tile', name:game, x,y,w,h,to,items:[] };
    a.items.push(u);
    gameArt(u,0,0,w,h,game);
    box(u,0,h-57,w,57,'#0B0C0DF2',{r:0});
    text(u,12,h-49,game,game.length>17?14:18,c.ink,{weight:750,w:w-24});
    text(u,12,h-23,subtitle||'Tap to select',10,selected?c.accent:c.muted,{w:w-24});
    box(u,0,0,w,h,null,{r:7,stroke:selected?c.accent:'#343539'});
    if(selected) {box(u,w-29,9,20,20,c.accent,{r:5}); poly(u,[[w-24,19],[w-20,23],[w-14,15]],c.dark,2);}
  }
  for(const a of d.boards) {
    a.revision='night-shift-2';
    // Proposed web pricing. Store checkout continues to use store-localized prices.
    const visit = items => items.forEach(i=>{
      if(i.type==='text') i.value=i.value.replace(/NPR 399/g,'NPR 299').replace(/Sandbox price/g,'Monthly pass').replace(/Sample price for sandbox testing\./g,'One-time payment · Manual renewal.');
      if(i.type==='text'&&a.section.startsWith('Website')) {
        const copy={
          'Hosted test checkout':'Secure wallet checkout', 'Test total':'Total',
          'Choose a wallet for your test payment.':'Choose how you’d like to pay.',
          'Verified sandbox payment':'Payment verified', 'Sandbox payment pending':'Payment pending',
          'Test payment confirmed':'You’re ready to play', 'Test receipt':'Receipt',
          'Verified sandbox order':'Payment verified',
        };
        i.value=copy[i.value]||i.value;
        i.value=i.value.replace('30-day test pass','30-day pass').replace(' · Sample receipt',' · Receipt');
      }
      if(i.items) visit(i.items);
    }); visit(a.items);
    if(a.section.startsWith('Mobile')) {
      // Navigation uses quiet labels and a small active indicator instead of three boxed buttons.
      const activeTab=a.items.find(i=>i.type==='box'&&i.y===758);
      a.items=a.items.filter(i=>!(i.type==='box'&&i.y===758));
      for(const i of a.items.filter(i=>i.role==='Button'&&i.y===760)) {
        i.items.filter(n=>n.type==='box').forEach(n=>{n.fill=null;n.stroke=null;});
        const t=i.items.find(n=>n.type==='text');
        t.value=t.value.replace(/^[▶◴◉]\s*/, ''); t.size=13;
        if(activeTab&&i.x===activeTab.x) { t.fill=c.accent; box(i,36,43,26,2,c.accent,{r:1}); }
      }
      const isFree=/Free game picker/.test(a.name);
      const isPicker=/ · Pick a game(?: · |$)/.test(a.name);
      if(!isPicker&&!isFree) continue;
      const old=a.items.filter(i=>i.role==='Game tile');
      if(old.length!==4) continue;
      const selected=old.find(i=>i.items.some(n=>n.stroke===c.accent));
      const game=selected?selected.name:old[0].name;
      const action=a.items.find(i=>i.role==='Button'&&/Optimize/.test(i.name));
      const account=a.name.split(' · ')[0]+' · '+(isFree?'Check existing access':'Account');
      const prefix=a.name.split(' · ')[0]+' · ';
      const resumed=/Resumed/.test(a.name);
      a.items=[];
      text(a,26,15,'9:41',13,c.ink,{weight:700}); text(a,299,15,'5G   ▰',12,c.ink,{w:65,align:'right'});
      logo(a,24,52);
      button(a,282,50,84,'Account',{kind:'ghost',h:36,to:account});
      text(a,24,111,'YOUR NEXT SESSION',10,c.accent,{mono:true,weight:600});
      text(a,24,132,'Pick your game.',39,c.ink,{weight:800,w:342});
      text(a,24,187,'We’ll find the best measured route.',14,c.muted,{w:342});
      box(a,24,226,342,44,c.panel,{stroke:c.line,r:7});
      poly(a,[[39,240],[48,240],[52,244],[52,250],[48,254],[41,254],[37,250],[37,244],[39,240]],c.muted,1.5);
      line(a,51,253,56,258,c.muted,1.5); text(a,67,240,'Search your games',13,c.muted);
      text(a,24,290,'MOBILE LIBRARY',10,c.muted,{mono:true,weight:600});
      text(a,268,290,'4 supported',11,c.muted,{w:98,align:'right'});
      old.forEach((i,k)=>poster(a,24+(k%2)*177,319+Math.floor(k/2)*154,165,140,i.name,!isFree&&i.name===game,i.to,isFree?'Check route  ↗':i.name===game?'Selected  ·  Ready to check':'Select game'));
      box(a,24,640,342,37,c.soft,{r:6});
      text(a,36,651,isFree?(resumed?'59 min free remaining':'60 min free remaining'):'Pass active  ·  Ready when you are',12,c.accent,{weight:600,w:312});
      if(action) button(a,24,692,342,'Optimize & play',{h:50,to:action.to});
      else text(a,24,701,'Choose a game to check its route.',13,c.muted,{w:342,align:'center'});
      line(a,0,760,390,760);
      for(const [k,label] of ['Play','History','Account'].entries()) {
        button(a,16+122*k,769,114,label,{kind:'ghost',h:38,to:prefix+(k===0?(isFree?'Free game picker':'Pick a game'):k===1?'Session history':isFree?'Check existing access':'Account')});
        const u=a.items[a.items.length-1];u.items[0].stroke=null;
        if(k===0){u.items[1].fill=c.accent;box(u,43,35,28,2,c.accent,{r:1});}
      }
      box(a,124,829,142,4,c.muted,{r:2});
    }
    if(a.section==='Desktop · Windows') {
      if(/Free game picker/.test(a.name)) {
        const games=a.items.filter(i=>i.role==='Game tile');
        const links=a.items.filter(i=>i.role==='Button');
        a.items=[];
        logo(a,40,35);text(a,40,119,'A better route starts here.',51,c.ink,{weight:800,w:1000});
        text(a,42,191,'Pick a game. We’ll compare the direct path and available relays.',17,c.muted,{w:1000});
        pill(a,914,40,/Resumed/.test(a.name)?'59 min free left':'60 min free left',{w:242});
        games.forEach((i,k)=>poster(a,40+k*378,266,364,288,i.name,false,i.to,'Check route  ↗'));
        text(a,42,589,'Free time counts only while optimized routing is active.',14,c.muted,{w:1030});
        links.forEach((i,k)=>button(a,40+k*344,654,326,i.name,{kind:'secondary',to:i.to}));
      }

      // Active item carries the only filled navigation surface.
      for(const i of a.items.filter(i=>i.role==='Button'&&i.x===16&&i.w===171)){
        const active=a.items.some(n=>n.type==='box'&&n.x===10&&n.y===i.y+4);
        i.items[0].stroke=null;i.items[0].fill=active?c.raised:null;
        i.items[1].fill=active?c.ink:c.muted;i.items[1].align='left';i.items[1].x=16;
      }
      if(/Game picker/.test(a.name)) {
        const tiles=a.items.filter(i=>i.role==='Game tile');
        if(tiles.length===3){
          a.items=a.items.filter(i=>i.role!=='Game tile'&&!(i.type==='text'&&i.x===259&&i.y>=579&&i.y<=600));
          tiles.forEach((i,k)=>{
            const active=i.items.some(n=>n.stroke===c.accent);
            poster(a,259,281+k*128,369,114,i.name,active,i.to,k===2?'Steam · Supported':'Installed · Ready to play');
          });
        }
      }
      // A session failure is a separate prototype state, not a customer-facing preview action.
      for(const i of a.items.filter(i=>i.role==='Button'&&i.name==='Preview a route interruption')) {
        i.name='Connection health';i.items.find(n=>n.type==='text').value='Connection health';
      }
    }
  }

  const home=d.boards.find(a=>a.name==='01 Website · Desktop · Home');
  if(home){
    const old=home.items.filter(i=>i.role==='Button');
    const plans=old.find(i=>i.name==='See plans & downloads');
    home.items=home.items.filter(i=>i.y<76||(i.type==='poly'&&Math.max(...i.points.map(p=>p[1]))<76));home.h=1080;
    for(const i of home.items.filter(i=>i.role==='Button'))i.items[0].stroke=null;
    text(home,88,150,'YOUR FIRST HOUR IS FREE',11,c.accent,{mono:true,weight:600});
    text(home,84,193,'STAY IN',82,c.ink,{weight:800,w:610});
    text(home,84,291,'THE FIGHT.',82,c.accent,{weight:800,w:610});
    text(home,88,414,'Flagg looks for a faster way to your game server, so you can spend more time in the match.',20,c.muted,{w:535});
    button(home,88,531,240,'See app availability',{h:52,to:plans.to});
    button(home,344,531,202,'Find your game',{kind:'secondary',h:52,to:'Website · Desktop · Supported games'});
    text(home,88,605,'Setup and connection checks are free.',13,c.muted,{w:530});
    box(home,734,139,618,517,c.dark,{stroke:c.line,r:10});
    text(home,756,159,'HOW FLAGG HELPS',11,c.muted,{mono:true,weight:600});
    pill(home,1178,151,'First session',{w:150,color:c.green});
    gameArt(home,754,198,578,194,'VALORANT');
    box(home,754,338,578,54,'#0B0C0DEB',{r:0});
    text(home,774,350,'VALORANT',28,c.ink,{weight:750});
    text(home,1162,357,'Singapore',12,c.muted,{w:148,align:'right'});
    text(home,774,420,'Your first hour',15,c.muted,{weight:650});
    text(home,774,456,'Play free',46,c.accent,{weight:750});
    text(home,774,531,'One hour of optimized play per account.',16,c.ink,{w:530});
    text(home,774,575,'Prepaid passes when you want more time.',14,c.muted,{w:530});
    text(home,774,614,'No automatic renewal.',12,c.muted,{w:530});
    line(home,88,712,1352,712);
    text(home,88,748,'SAVE YOUR FREE HOUR FOR PLAY.',33,c.ink,{weight:750,w:1000});
    [
      ['Pick your game','Start with a supported title and the region you play in.'],
      ['Let Flagg handle the connection','Flagg checks for a faster path before you queue.'],
      ['See your time with Flagg','See which games you used Flagg with and for how long.'],
    ].forEach(([title, detail], index) => {
      const x = 88 + index * 428;
      text(home,x,842,title,23,c.ink,{weight:700});
      text(home,x,885,detail,15,c.muted,{w:390});
    });
    line(home,88,990,1352,990);logo(home,88,1020);
    text(home,1000,1028,'Windows  /  Android  /  iOS',13,c.muted,{w:352,align:'right'});
  }
  const monthlyPass=productContract.plans.find(plan=>plan.id==='monthly');
  const longPass=productContract.plans.find(plan=>plan.id==='half-year');
  const monthlyTotal=monthlyPass.amountMinor*(longPass.days/monthlyPass.days);
  const passSaving=Math.floor(100*(monthlyTotal-longPass.amountMinor)/monthlyTotal);
  const savingCopy='Save '+passSaving+'% vs. monthly';
  const pricing=d.boards.find(a=>a.name==='02 Website · Desktop · Pricing & downloads');
  if(pricing){
    const destinations=pricing.items.filter(i=>i.role==='Button');
    const buy=destinations.find(i=>i.name==='Continue to checkout');
    pricing.items=pricing.items.filter(i=>i.y<100||(i.type==='poly'&&Math.max(...i.points.map(p=>p[1]))<100));pricing.h=1120;
    text(pricing,88,130,'Flagg passes.',57,c.ink,{weight:800,w:1264});
    text(pricing,90,213,'Start with one free hour. Pick a prepaid pass when you’re ready.',18,c.muted,{w:1200});
    pill(pricing,90,260,'ONE HOUR FREE',{w:254});
    const plans=productContract.plans.map((p,i)=>[p.name.toUpperCase(),String(p.amountMinor/100),p.days+' days',['For the weekend grind.','Your everyday queue.',savingCopy][i]]);
    plans.forEach(([name,price,duration,desc],k)=>{
      const x=88+k*428;
      box(pricing,x,328,408,390,k===1?'#20251A':c.panel,{stroke:k===1?c.accent:c.line,r:9});
      if(k===1){box(pricing,x,308,408,28,c.accent,{r:4});text(pricing,x,314,'EVERYDAY PLAY',10,c.dark,{mono:true,weight:700,w:408,align:'center'});}
      text(pricing,x+28,363,name,12,k===1?c.accent:c.muted,{mono:true,weight:600});
      text(pricing,x+28,412,'NPR',13,c.muted);text(pricing,x+26,437,price,72,c.ink,{weight:800});
      text(pricing,x+28,530,duration+' · One-time payment',14,c.muted,{w:352});
      line(pricing,x+28,572,x+380,572);text(pricing,x+28,595,desc,17,c.ink,{weight:600});
      // Each pass preserves its order summary and payment recovery destinations.
      button(pricing,x+28,644,352,'Choose '+duration,{kind:k===1?'primary':'secondary',to:buy&&buy.to});
    });
    text(pricing,88,761,'Get your setup ready.',32,c.ink,{weight:750});
    text(pricing,88,812,'Windows  ·  Android  ·  iOS',17,c.muted);
    text(pricing,88,848,'Installers and store releases are pending. Your pass stays with your account.',14,c.muted,{w:850});
    text(pricing,88,921,'Payment options depend on availability',19,c.ink,{weight:650});
    text(pricing,88,955,'Prepaid access. Manual renewal. No automatic charges.',14,c.muted);
    line(pricing,88,1030,1352,1030);logo(pricing,88,1057);
  }
  // Keep the chosen duration through Google handoff, wallet selection and payment recovery.
  const originals=d.boards.filter(a=>a.section.startsWith('Website') &&
    /Google sign-in|Wallet checkout|Checking payment|Confirmed payment|Canceled or expired payment|Checkout Google handoff|Checkout sign-in canceled|Checkout session expired|Verifying payment|Wallet handoff|Account and receipts|Refunded order|Order sign in|Receipt belongs to another account/.test(a.name));
  for(const [suffix,amount,duration] of [['Weekly',149,'7 days'],['Six months',999,'6 months']]) {
    const mapping=new Map(originals.map(a=>[a.name,a.name+' · '+suffix]));
    for(const original of originals) {
      const a=JSON.parse(JSON.stringify(original));a.name=mapping.get(original.name);a.flow='Checkout · '+suffix;
      const update=items=>items.forEach(i=>{
        if(i.to&&mapping.has(i.to))i.to=mapping.get(i.to);
        if(i.value)i.value=i.value.replace(/NPR 299/g,'NPR '+amount).replace(/30 days/g,duration).replace(/30-day/g,suffix==='Weekly'?'7-day':'6-month');
        if(i.items)update(i.items);
      });update(a.items);
      if(a.auto&&mapping.has(a.auto.to))a.auto.to=mapping.get(a.auto.to);
      d.boards.push(a);
    }
    const desktopPlan=d.boards.find(a=>a.name==='02 Website · Desktop · Pricing & downloads');
    const selected=desktopPlan.items.find(i=>i.role==='Button'&&i.name==='Choose '+duration.replace('6 months','180 days').replace('1 month','30 days'));
    if(selected) selected.to=mapping.get('03 Website · Desktop · Google sign-in');
  }
  const phonePlans=d.boards.find(a=>a.name==='08 Website · Phone · Pricing');
  if(phonePlans){
    phonePlans.h=1080;phonePlans.items=phonePlans.items.filter(i=>i.y<70||(i.type==='poly'&&Math.max(...i.points.map(p=>p[1]))<70));
    text(phonePlans,24,106,'Flagg passes.',37,c.ink,{weight:800,w:342});
    text(phonePlans,24,164,'Your first hour of optimized play is free.',15,c.muted,{w:342});
    const options=productContract.plans.map((plan,index)=>[plan.name,String(plan.amountMinor/100),plan.days+' days',[' · Weekly','',' · Six months'][index]]);
    options.forEach(([name,price,duration,suffix],k)=>{
      const y=222+k*224;
      box(phonePlans,24,y,342,204,k===1?'#20251A':c.panel,{stroke:k===1?c.accent:c.line,r:8});
      text(phonePlans,42,y+18,name.toUpperCase(),11,k===1?c.accent:c.muted,{mono:true,weight:600});
      text(phonePlans,41,y+45,'NPR '+price,44,c.ink,{weight:800});
      text(phonePlans,42,y+104,duration+' · One-time payment',13,c.muted);
      if(k===2)text(phonePlans,42,y+124,savingCopy,13,c.accent,{weight:700});
      button(phonePlans,42,y+146,306,'Choose '+duration,{kind:k===1?'primary':'secondary',h:42,to:'09 Website · Phone · Google sign-in'+suffix});
    });
    text(phonePlans,24,932,'Payment options depend on availability',17,c.ink,{weight:650});
    text(phonePlans,24,970,'PC + phone. Manual renewal. No auto charges.',12,c.muted,{w:342});
    text(phonePlans,24,1016,'Google sign-in keeps your access together.',12,c.muted,{w:342});
  }

}
