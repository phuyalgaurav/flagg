// Prototype routes for identity and purchase decisions on each distribution channel.
function drawAccessFlows(d) {
  const { c, board, box, text, line, logo, gameArt, pill, button } = d;
  const account = 'player@example.com';
  const devices = [
    { key: 'Mobile · Android', prefix: 'Android · ', w: 390, kind: 'android', picker: 'Pick a game', buy: 'Get a pass' },
    { key: 'Mobile · iOS', prefix: 'iOS · ', w: 390, kind: 'ios', picker: 'Pick a game', buy: 'Get a pass' },
    { key: 'Desktop · Windows', prefix: 'Desktop / ', w: 1200, kind: 'windows', picker: 'Game picker', buy: 'Continue on the website' },
  ];

  function drawStep(config, step, title, detail, options = {}) {
    const { w, key, prefix, kind } = config;
    const mobile = w < 500;
    const web = kind === 'web';
    const a = board(prefix + step, w, mobile ? 844 : 760, key);
    a.flow = options.flow || 'First run and access';
    a.revision = 'access-4';
    const x = mobile ? 24 : w === 1200 ? 259 : 414;
    const width = mobile ? 342 : w === 1200 ? 682 : 612;
    const inside = mobile ? x : x + 38;
    const content = mobile ? width : width - 76;
    const header = mobile ? 48 : 35;
    logo(a, mobile ? x : 62, header);
    line(a, mobile ? x : 62, mobile ? 92 : 86, mobile ? w - x : w - 62, mobile ? 92 : 86);
    if (!mobile) {
      box(a, x, 121, width, 582, c.panel, { r: 6, stroke: c.line, name: 'Flow panel' });
      if (!web) text(a, w - 283, header + 9, 'Windows app', 14, c.muted, { w: 218, align: 'right' });
    } else if (!web) {
      text(a, 26, 16, '9:41', 13, c.ink, { weight: 700 });
      text(a, 299, 16, '5G   ▰', 13, c.ink, { w: 65, align: 'right' });
      box(a, 124, 824, 142, 4, c.muted);
    } else {
      text(a, 243, header + 9, 'Flagg website', 12, c.muted, { w: 123, align: 'right' });
    }
    const top = mobile ? 124 : 154;
    const head = options.art ? top + (mobile ? 164 : 122) : top + 42;
    if (options.art) gameArt(a, inside, top, content, mobile ? 139 : 102, kind === 'windows' ? 'VALORANT' : 'PUBG MOBILE');
    else pill(a, inside, top, options.badge || 'Flagg access', { color: options.color || c.accent });
    const titleSize = mobile ? 35 : 41;
    const needsTwoLines = title.length * titleSize * 0.61 >= content;
    const gap = needsTwoLines ? Math.ceil(titleSize * 2.48) + 7 : Math.ceil(titleSize * 1.24) + 12;
    text(a, inside, head, title, titleSize, c.ink, { w: content, weight: 750 });
    text(a, inside, head + gap, detail, 15, c.muted, { w: content });
    const y = options.art ? (mobile ? 493 : 432) : (mobile ? 369 : 356);
    if (options.note) {
      box(a, inside, y, content, mobile ? 100 : 83, mobile ? c.panel : c.dark, { stroke: c.line, name: options.note[0] });
      text(a, inside + 15, y + 14, options.note[0], 15, options.color || c.ink, { weight: 650, w: content - 30 });
      text(a, inside + 15, y + 37, options.note[1], 13, c.muted, { w: content - 30 });
    }
    const actionsY = mobile ? 545 : 489;
    const actions = options.actions || [];
    actions.forEach(([caption, target, treatment], i) => {
      button(a, inside, actionsY + i * 54, content, caption, { to: target, kind: treatment || (i ? 'secondary' : 'primary'), h: 46 });
    });
    if (options.foot) text(a, inside, mobile ? 757 : 660, options.foot, 12, c.muted, { w: content });
    return a;
  }

  const appendAction = (frame, x, y, w, caption, to) => button(frame, x, y, w, caption, { kind: 'secondary', to, h: 44 });
  const get = (name) => {
    const a = d.boards.find((frame) => frame.name === name);
    if (!a) throw new Error('Missing Flagg flow frame: ' + name);
    return a;
  };
  function retarget(a, label, to) {
    const control = a.items.find((item) => item.role === 'Button' && item.name === label);
    if (!control) throw new Error(`Missing control ${label} in ${a.name}`);
    control.to = to;
  }
  function relabel(a, label, value, to) {
    const control = a.items.find((item) => item.role === 'Button' && item.name === label);
    if (!control) throw new Error(`Missing control ${label} in ${a.name}`);
    control.name = value;
    control.items.find((item) => item.type === 'text').value = value;
    control.to = to;
  }
  function markChanged(a) { a.revision = 'access-1'; }

  for (const config of devices) {
    const { prefix, kind, picker, buy } = config;
    const name = (step) => prefix + step;
    const go = (caption, step, style) => [caption, name(step), style];
    const android = kind === 'android';
    const ios = kind === 'ios';
    const windows = kind === 'windows';
    const signIn = 'Sign in';
    const noPassAction = android ? go('Use an existing pass', 'Billing unavailable') : go(windows ? 'Buy a pass' : 'Get a pass', buy);
    const checkExisting = go('I already have a pass', 'Check existing access');
    const open = (step, title, detail, options) => drawStep(config, step, title, detail, options);

    const first = open('First launch', 'Pick a game. Play.', 'Flagg checks your connection to the game and uses the best measured route.', {
      art: true,
      actions: [go('Get started', signIn), go('I already have an account', 'Returning sign in')],
      foot: 'Flagg requests connection permission when you first optimize a game.',
    });
    first.flowRank = 0;
    open('Returning sign in', 'Sign in to your account', 'Use the same account you used to buy your pass. Your access follows that account.', {
      flow: 'Sign-in', actions: [go('Continue with Google', 'Returning with an active pass', 'google'), ...(ios ? [go('Sign in with Apple', 'Returning with an active pass', 'apple')] : []), go('Back', 'First launch')],
    });
    const approval = open('Google sign-in handoff', 'Finish signing in', windows ? 'Your browser opens Google sign-in. Return to Flagg when the confirmation appears.' : 'Complete Google sign-in in the system browser to return to Flagg.', {
      flow: 'Sign-in', badge: 'Google sign-in',
      actions: [go('Continue after sign-in', 'Checking access'), go('Cancel sign-in', 'Sign-in canceled'), go('Can’t connect', 'Sign-in unavailable')],
      foot: 'Illustrative browser handoff. Flagg never asks for your Google password in the app.',
    });
    approval.flowRank = 1;
    if (ios) open('Apple sign-in handoff', 'Sign in with Apple', 'The iOS system sheet lets you continue with your Apple Account.', {
      flow: 'Sign-in', badge: 'Apple system sheet', actions: [go('Continue after sign-in', 'Checking access', 'apple'), go('Cancel sign-in', 'Sign-in canceled')],
    });
    open('Sign-in canceled', 'Sign-in canceled', 'Sign in when you’re ready. Your device and purchases are still linked to your account.', {
      flow: 'Sign-in recovery', badge: 'Sign-in stopped', actions: [go('Try again', signIn), go('Back to welcome', 'First launch')],
    });
    open('Sign-in unavailable', 'Couldn’t sign in', 'Check your internet connection, then reopen the sign-in window.', {
      flow: 'Sign-in recovery', badge: 'Connection required', color: c.amber, actions: [go('Try again', signIn), go('Back to welcome', 'First launch')],
    });
    open('Signed out', 'You’re signed out', 'Sign back in to use your pass and see your saved sessions. Any active optimized route has ended.', {
      flow: 'Sign-in recovery', actions: [go('Sign in', 'Returning sign in'), go('Back to welcome', 'First launch')],
    });
    open('Session expired', 'Sign in again', 'For your security, this session has expired. Return to your game after signing back in.', {
      flow: 'Sign-in recovery', badge: 'Session expired', color: c.amber, actions: [go('Sign in again', 'Returning sign in'), go('Use the direct connection', 'Play without optimization')],
      foot: 'An active route ends when its valid access lease expires.',
    });
    open('Play without optimization', 'Play on your normal connection', 'Your game can still use the internet. Flagg route optimization is paused until you sign in and verify access.', {
      flow: 'Access recovery', actions: [go('Sign in', 'Returning sign in'), go('Back to welcome', 'First launch')],
    });
    const checking = open('Checking access', 'Checking your pass', 'Flagg is looking up access for the account you signed in with.', {
      badge: 'Checking access', note: ['Signed in as', account], foot: 'Example outcome for a new account without a purchase.',
    });
    d.auto(checking, name('No active pass'), 1900);
    open('No active pass', 'Start with 1 hour free', 'You have 60 minutes of optimized game routing on this account. Use them across your signed-in devices.', {
      badge: 'Free tier', note: ['60 minutes available', 'Time counts while an optimized route is active. Direct play and setup use no minutes.'],
      actions: [go('Start free', 'Free game picker'), checkExisting, go('Switch account', 'Returning sign in')],
      foot: 'One allowance per account. No payment details or automatic charge.',
    });
    const trial = (step, title, detail, options) => open(step, title, detail, { flow: 'Free hour and paywall', ...options });
    const gameNames = windows ? ['VALORANT', 'Counter-Strike 2', 'Dota 2'] : ['PUBG MOBILE', 'Free Fire', 'Mobile Legends', 'Call of Duty: Mobile'];
    const freePicker = trial('Free game picker', 'Pick a game', 'Choose a game to check its route.', { badge: '60m free available' });
    const gx = windows ? 297 : 24;
    const gw = windows ? 606 : 342;
    gameNames.forEach((game, i) => {
      d.tile(freePicker, gx, 290 + i * 69, gw, 58, game, windows ? 'Windows' : ios ? 'iOS' : 'Android', { to: name('Free permission · ' + game) });
    });
    button(freePicker, gx, windows ? 534 : 590, gw, 'Check my existing pass', { kind: 'secondary', to: name('Check existing access') });
    button(freePicker, gx, windows ? 592 : 648, gw, 'Play without optimization', { kind: 'ghost', to: name('Play without optimization') });
    for (const game of gameNames) {
      const paid = windows ? 'Windows' : ios ? 'iOS' : 'Android';
      const withGame = (stage) => stage + ' · ' + game;
      trial(withGame('Free permission'), 'Allow route optimization', `${paid} asks for connection permission on first use. Flagg will then compare routes for ${game}.`, {
        badge: 'System permission', note: ['Free balance stays saved', 'Permission and route checks do not use the allowance.'],
        actions: [go('Allow and check', withGame('Free measuring')), go('Not now', 'Free game picker')],
      });
      const testing = trial(withGame('Free measuring'), 'Checking routes', `Flagg is comparing direct and eligible relay paths for ${game}.`, {
        badge: 'Free tier', actions: [go('Cancel check', 'Free game picker')],
      });
      d.auto(testing, name(withGame('Free ready')), 2600);
      trial(withGame('Free ready'), 'Ready to play', `${game} has a better measured route in this example. Start the optimized route when you’re ready.`, {
        badge: 'Free tier', note: ['Measured RTT · Example', 'Direct 84 ms · Optimized 58 ms'],
        actions: [go('Optimize & play', withGame('Free playing')), go('Play directly', 'Free direct route'), go('Choose another game', 'Free game picker')],
      });
      trial(withGame('Free playing'), game, 'The optimized route is active. Your free balance is shared by all devices on this account.', {
        badge: '59m free left', color: c.green, note: ['Route active', 'The timer pauses when you disconnect.'],
        actions: [go('Disconnect', 'Free time paused'), go('Preview low balance', 'Free time almost used')],
      });
    }
    const resumed = board(name('Free game picker · Resumed balance'), freePicker.w, freePicker.h, config.key);
    resumed.flow = 'Free hour and paywall';
    resumed.revision = 'access-4';
    resumed.bg = freePicker.bg;
    resumed.items = JSON.parse(JSON.stringify(freePicker.items).replaceAll('60m free available', '59m free left'));
    trial('Free time paused', 'You have 59 minutes left', 'Your optimized route ended. The balance stays on your account for your next session.', {
      badge: 'Free tier paused', actions: [go('Choose a game', 'Free game picker · Resumed balance'), checkExisting],
    });
    trial('Free direct route', 'Use your normal connection', 'Your direct connection is available and won’t use any free minutes.', {
      badge: 'Free time unchanged', actions: [go('Choose another game', 'Free game picker'), go('Done', 'Free time paused')],
    });
    trial('Free time almost used', '5 minutes of free time left', 'When the free hour is used, optimization ends. Your game might need to reconnect on the direct connection.', {
      badge: '5m free left', color: c.amber,
      actions: [android ? noPassAction : go(windows ? 'Buy a pass' : 'Get a pass', buy), go('Preview the limit', 'Free time used'), go('Disconnect', 'Free time paused')],
      foot: 'Preview state for the in-session warning. Purchasing is optional.',
    });
    if (android) trial('Free time used · Play Billing enabled', 'Your free hour is used', 'Get a pass to continue optimized routing. Your ordinary internet connection stays available.', {
      badge: '0m free left', color: c.amber,
      note: ['Store checkout available', 'Eligible Play Billing release · Localized price shown by Google Play'],
      actions: [go('Get a pass', buy), go('Restore purchase', 'Restore purchases'), go('Continue without optimization', 'Play without optimization')],
    });
    trial('Free time used', 'Your free hour is used', android ? 'Optimization is locked for this account. An active pass unlocks routing again.' : 'Get a pass to keep using optimized routes. Your ordinary internet connection is available.', {
      badge: '0m free left', color: c.amber, note: ['Optimization paused', 'Your selected game stays saved. Reconnect the game if the connection dropped.'],
      actions: android ? [go('Check existing access', 'Check existing access'), go('Continue without optimization', 'Play without optimization')] : [noPassAction, checkExisting, go('Continue without optimization', 'Play without optimization')],
      foot: 'The free hour is a one-time allowance. Reinstalling does not reset it.',
    });
    open('Returning with an active pass', 'Your pass is ready', 'Your active pass has synced. Continue to your game library.', {
      badge: 'Access active', color: c.green, note: ['Account verified', account + ' · 18 days left (example)'], actions: [go('Choose a game', picker)],
    });
    open('Check existing access', 'Check your existing pass', 'Make sure you’re signed in with the account that received the purchase confirmation.', {
      flow: 'Access recovery', note: ['Checking this Flagg account', account],
      actions: [go('Check access', 'Returning with an active pass'), ...(!windows ? [go('Restore store purchase', 'Restore purchases')] : []), go('Switch account', 'Returning sign in')],
      foot: 'Example success path. A missing or unverified purchase keeps access locked.',
    });
    open('Access expired', 'Your pass expired', 'Your sessions are saved. A new pass restores access on your signed-in devices.', {
      flow: 'Access recovery', badge: 'Pass expired', color: c.amber, note: ['Prior pass', 'Ended 17 November 2026 · Example account'],
      actions: [android ? checkExisting : go('Get a new pass', buy), go('Play without optimization', 'Play without optimization')],
    });
    open('Access check offline', 'Connect to check access', 'Flagg can’t verify your pass right now. Reconnect and try again before starting a new optimization session.', {
      flow: 'Access recovery', badge: 'Offline', color: c.amber, actions: [go('Try again', 'Checking access'), go('Use the direct connection', 'Play without optimization')],
    });
    open('Purchase on another account', 'Check which account paid', 'Your store receipt or order is linked to a different Flagg account.', {
      flow: 'Access recovery', badge: 'Account mismatch', color: c.amber,
      note: ['Current account', `${account}. Switch to the account on your receipt.`],
      actions: [go('Switch account', 'Returning sign in'), go('Check existing access', 'Check existing access')],
    });
    open('Device limit reached', 'Your device list is full', 'Remove a device to use Flagg here. Removing an active device ends its optimized connection.', {
      flow: 'Access recovery', badge: 'Device limit', color: c.amber, note: ['3 of 3 devices registered', 'Example account · Windows PC, Android phone, iPhone'],
      actions: [go('Review device removal', 'Remove another device'), go('Use the direct connection', 'Play without optimization')],
    });
    open('Remove another device', 'Remove Windows PC?', 'This device will lose access and any active optimized route will end. You can add it again later.', {
      flow: 'Access recovery', badge: 'Manage devices', actions: [go('Remove Windows PC', 'Returning with an active pass', 'danger'), go('Cancel', 'Device limit reached')],
    });
    open('Session limit reached', 'Flagg is in use on another device', 'Disconnect the other session before optimizing this device.', {
      flow: 'Access recovery', badge: 'Session limit', color: c.amber, note: ['Connected device', 'Windows PC · VALORANT · Example session'],
      actions: [go('Check again', 'Returning with an active pass'), go('Use the direct connection', 'Play without optimization')],
    });
    if (windows) {
      open('Account on the website', 'Manage your pass in your browser', 'Use the same Google account to view orders, receipts and device access.', {
        flow: 'Account and settings', note: ['Signed in as', account], actions: [go('Back to settings', 'Account and settings')],
      });
      open(buy, 'Finish checkout in your browser', 'Buy a pass with the same Google account. Return here after the website confirms payment.', {
        flow: 'Web purchase handoff', badge: 'Checkout on the website', note: ['One prepaid pass', 'NPR 399 · 30 days · Example price · No automatic renewal'],
        actions: [go('Open browser checkout', 'Waiting for web purchase'), go('I already have a pass', 'Check existing access'), go('Back', 'No active pass')],
      });
      open('Waiting for web purchase', 'Waiting for payment confirmation', 'Keep the order in your browser. Once it’s verified, check access here and return to your game.', {
        flow: 'Web purchase handoff', badge: 'Payment pending', color: c.amber, note: ['Buying as', account],
        actions: [go('Check access', 'Returning with an active pass'), go('Reopen checkout', buy), go('Payment canceled', 'Web purchase canceled')],
        foot: 'Example refresh resolves after the website verifies your payment.',
      });
      open('Web purchase canceled', 'Checkout was canceled', 'Your account has no new pass. Check your order before starting another payment if you were charged.', {
        flow: 'Web purchase handoff', badge: 'Checkout canceled', color: c.amber,
        actions: [go('Open checkout again', buy), checkExisting, go('Back', 'No active pass')],
      });
    } else {
      if (ios) open('Active pass details', 'Your pass is active', 'This pass is linked to your Flagg account. You can manage store purchases under your Apple Account.', {
        flow: 'Account and settings', badge: 'Access active', color: c.green,
        note: ['Current pass', '18 days remaining · Example account'], actions: [go('Back to account', 'Account')],
      });
      open('Purchase verification', 'Checking your purchase', 'Flagg is verifying the store response. Keep your receipt if verification takes longer.', {
        flow: 'Native purchases', badge: 'Verifying purchase', note: ['Store confirmation received', 'Access starts after the store verifies the purchase.'],
        actions: [go('Check status', 'Purchase pending'), go('Return to access', 'No active pass')],
      });
      open('Purchase pending', 'Your purchase is pending', 'Your pass will be ready after the store confirms payment. Check again before purchasing a second time.', {
        flow: 'Native purchases', badge: 'Payment pending', color: c.amber,
        actions: [go('Check status again', 'Purchase verified'), go('Return to access', 'No active pass')],
        foot: 'Example recheck resolves once the store returns a verified purchase.',
      });
      open('Purchase canceled', 'Purchase canceled', 'Your pass hasn’t changed. If you were charged, restore or check your existing access before retrying.', {
        flow: 'Native purchases', badge: 'Purchase stopped', color: c.amber, actions: [go('Try again', buy), go('Restore purchase', 'Restore purchases'), go('Back', 'No active pass')],
      });
      open('Restore checking', 'Looking for purchases', 'Flagg checks your store purchases and the Flagg account that owns them.', {
        flow: 'Native purchases', badge: 'Checking store purchases', note: ['Signed in as', account],
        actions: [go('Use verified purchase', 'Purchase verified'), go('No purchase found', 'Restore result'), go('Wrong Flagg account', 'Purchase on another account')],
      });
    }

    const login = get(name(signIn));
    retarget(login, 'Continue with Google', name('Google sign-in handoff'));
    if (ios) retarget(login, 'Continue with Apple', name('Apple sign-in handoff'));
    const accountPage = get(name(windows ? 'Account and settings' : 'Account'));
    retarget(accountPage, 'Sign out', name('Signed out'));
    if (windows) retarget(accountPage, 'Manage account on website', name('Account on the website'));
    if (!windows) {
      if (android) retarget(accountPage, 'Manage pass', name('Billing unavailable'));
      else retarget(accountPage, 'Manage pass', name('Active pass details'));
      const plans = get(name(buy));
      retarget(plans, '‹  Back', name('No active pass'));
      const sheet = get(name('Store confirmation'));
      retarget(sheet, 'Preview verified purchase', name('Purchase verification'));
      retarget(sheet, 'Cancel', name('Purchase canceled'));
      const restore = get(name('Restore purchases'));
      retarget(restore, 'Check store purchases', name('Restore checking'));
      relabel(restore, 'Back to account', 'Back to access', name('No active pass'));
      relabel(restore, '‹  Account', '‹  Access', name('No active pass'));
      const missing = get(name('Restore result'));
      relabel(missing, 'Back to account', 'Back to access', name('No active pass'));
      relabel(missing, '‹  Account', '‹  Access', name('No active pass'));
      markChanged(missing);
      markChanged(restore);
      markChanged(sheet);
      if (android) {
        const unavailable = get(name('Billing unavailable'));
        relabel(unavailable, 'Back to account', 'Check existing access', name('Check existing access'));
        appendAction(unavailable, 24, 696, 342, 'Switch account', name('Returning sign in'));
        markChanged(unavailable);
      }
    }
    // Checkout after exhaustion must return to the exhausted gate on cancellation or pending payment.
    const exhaustedChain = windows
      ? [buy, 'Waiting for web purchase', 'Web purchase canceled']
      : [buy, 'Store confirmation', 'Purchase verification', 'Purchase pending', 'Purchase canceled'];
    const originalNames = exhaustedChain.map(name);
    const exhaustedNames = new Map(originalNames.map((original) => [original, original + ' · After free hour']));
    const gate = name('Free time used');
    const copyControl = (item) => {
      const copy = { ...item };
      if (item.to) copy.to = item.to === name('No active pass') || item.to === name('Account') || item.to === name('Account and settings') ? gate : exhaustedNames.get(item.to) || item.to;
      if (item.items) copy.items = item.items.map(copyControl);
      return copy;
    };
    originalNames.forEach((original) => {
      const source = get(original);
      const duplicate = board(exhaustedNames.get(original), source.w, source.h, source.section);
      duplicate.bg = source.bg;
      duplicate.revision = 'access-4';
      duplicate.flow = windows ? 'Web purchase handoff' : 'Native purchases';
      duplicate.items = source.items.map(copyControl);
      if (source.auto) duplicate.auto = { ...source.auto, to: exhaustedNames.get(source.auto.to) || source.auto.to };
    });
    for (const frame of [get(gate), get(name('Free time almost used')), ...(android ? [get(name('Free time used · Play Billing enabled'))] : [])]) {
      frame.items.forEach((item) => { if (exhaustedNames.has(item.to)) item.to = exhaustedNames.get(item.to); });
    }
    markChanged(login);
    markChanged(accountPage);
  }

  for (const phone of [false, true]) {
    const key = 'Website · ' + (phone ? 'Phone' : 'Desktop');
    const config = { w: phone ? 390 : 1440, key, prefix: key + ' · ', kind: 'web' };
    const name = (step) => config.prefix + step;
    const go = (caption, step, style) => [caption, name(step), style];
    const open = (step, title, detail, options) => drawStep(config, step, title, detail, options);
    const existing = d.boards.filter((a) => a.section === key);
    const find = (pattern) => existing.find((a) => pattern.test(a.name));
    const home = find(/· Home$/);
    const plans = find(/· Pricing/);
    const login = find(/· Google sign-in$/);
    const accountPage = find(/· Account and receipts$/);
    const checkout = find(/· Wallet checkout$/);
    const pending = find(/· Checking payment$/);
    const accountGate = open('Account sign-in gate', 'Sign in to view your account', 'See your pass, receipts and device access on this device.', {
      flow: 'Sign-in', actions: [go('Continue with Google', 'Account Google handoff', 'google'), ['Back to website', home.name]],
    });
    const purchaseSignIn = open('Checkout Google handoff', 'Finish Google sign-in', 'When you return, you’ll continue to the same 30-day pass checkout.', {
      flow: 'Sign-in', note: ['Saved purchase', 'Flagg Plus · 30 days · NPR 399 sample price'],
      actions: [['Continue after sign-in', checkout.name], go('Cancel sign-in', 'Checkout sign-in canceled')],
    });
    open('Checkout sign-in canceled', 'Sign-in canceled', 'Your plan is saved. Sign in again when you’re ready to continue checkout.', {
      flow: 'Sign-in recovery', badge: 'Checkout paused', actions: [['Resume sign-in', login.name], ['Back to plans', plans.name]],
    });
    open('Account Google handoff', 'Return to your account', 'You’ll return to your account after Google confirms your sign-in.', {
      flow: 'Sign-in', actions: [[ 'Continue after sign-in', accountPage.name ], go('Cancel sign-in', 'Account sign-in canceled')],
    });
    open('Account sign-in canceled', 'Sign-in canceled', 'Sign in again to see your account and orders.', {
      flow: 'Sign-in recovery', actions: [['Resume sign-in', accountGate.name], ['Back to website', home.name]],
    });
    open('Checkout session expired', 'Sign in to resume checkout', 'Your login expired. Sign back in to resume the same order and check its status before paying again.', {
      flow: 'Sign-in recovery', badge: 'Session expired', color: c.amber,
      actions: [go('Sign in', 'Order sign in'), ['Back to sales page', home.name]],
    });
    open('Order sign in', 'Sign in to check your order', 'Use the same Google account you used at checkout. Your order stays linked to that account.', {
      flow: 'Sign-in recovery', actions: [['Continue with Google', pending.name, 'google'], go('Use another account', 'Receipt belongs to another account')],
    });
    open('Receipt belongs to another account', 'This order belongs to another account', 'Switch to the account that started this order to see the receipt or verify its payment.', {
      flow: 'Payment recovery', badge: 'Account mismatch', color: c.amber, actions: [go('Switch account', 'Order sign in'), ['Go to my account', accountGate.name]],
    });
    open('Signed out', 'You’re signed out', 'Sign in again to see your access, orders and receipts.', {
      flow: 'Sign-in recovery', actions: [['Sign in', accountGate.name], ['Back to website', home.name]],
    });
    open('Account without a pass', 'Your free hour is available', 'Use Flagg on a supported device to spend your 60 free minutes. You can also buy a pass on this website.', {
      flow: 'Account and settings', badge: '60m free available',
      note: ['Signed in as', account], actions: [['Buy a 30-day pass', checkout.name], go('Check an existing order', 'Order sign in'), go('Sign out', 'Signed out')],
    });
    open('Free hour used', 'Your free hour is used', 'Buy a pass to use optimized routes again on devices signed in to this Flagg account.', {
      flow: 'Free hour and paywall', badge: '0m free left', color: c.amber,
      note: ['Flagg Plus', '30 days · NPR 399 example price · One-time payment'],
      actions: [['Buy a 30-day pass', checkout.name], go('Check an existing order', 'Order sign in'), ['Back to website', home.name]],
    });
    open('Refunded order', 'Payment refunded', 'This order was refunded. Access provided by this order has ended.', {
      flow: 'Payment recovery', badge: 'Refunded', color: c.amber, note: ['Refund details', 'NPR 399 · Example verified refund'],
      actions: [go('Check access status', 'Free hour used'), go('View orders', 'Order sign in')],
    });
    for (const alternate of [false, true]) {
      const suffix = alternate ? ' · Khalti' : '';
      const wallet = alternate ? 'Khalti' : 'eSewa ePay';
      const method = find(new RegExp('· Wallet checkout' + suffix + '$'));
      const status = find(new RegExp('· Checking payment' + suffix + '$'));
      const verifying = open('Verifying payment' + suffix, 'Verifying payment', 'Flagg is checking the wallet’s response. Keep your order reference if you close this page.', {
        flow: alternate ? 'Khalti checkout' : 'eSewa checkout', badge: 'Verification in progress',
        note: ['Waiting for ' + wallet, 'NPR 399 · Example order'], actions: [[ 'Check status', status.name ]],
      });
      d.auto(verifying, status.name, 2000);
      const handoff = open('Wallet handoff' + suffix, 'Approve payment in ' + wallet, 'After authorizing the payment, return to Flagg. Access is added when the payment is verified.', {
        flow: alternate ? 'Khalti checkout' : 'eSewa checkout', badge: 'Hosted wallet handoff', note: ['Payment summary', 'NPR 399 · Flagg Plus 30-day pass · Example order'],
        actions: [['Return from wallet', verifying.name], ['Choose another method', method.name]],
      });
      retarget(method, `Continue to ${wallet}`, handoff.name);
      markChanged(method);
    }
    retarget(login, 'Continue with Google', purchaseSignIn.name);
    for (const a of [home, accountPage]) markChanged(a);
    // The compact website header keeps checkout sign-in, while a signed-out Account action has its own return path.
    if (phone) appendAction(home, 20, 835, 350, 'Account', accountGate.name);
    else appendAction(home, 88, 586, 182, 'Open account', accountGate.name);
    appendAction(accountPage, phone ? 20 : 370, 705, phone ? 350 : 250, 'Sign out', name('Signed out'));
  }
}
