function drawAppearance(d) {
  const { c, board, box, text, line, pill, button, logo, tile, gameArt, label } = d;
  const themes = [
    { name: 'Night Shift', bg: '#101113', panel: '#181A1E', accent: '#D8FB55', ink: '#EEF0F3' },
    { name: 'Midnight', bg: '#0E1724', panel: '#192940', accent: '#87D8FF', ink: '#EBF6FF' },
    { name: 'Ember', bg: '#1D1512', panel: '#2C201B', accent: '#FFAC72', ink: '#FFF1E9' },
    { name: 'Arcade', bg: '#161021', panel: '#241939', accent: '#D0A7FF', ink: '#F7EFFF' },
    { name: 'Custom', bg: '#14201D', panel: '#203129', accent: '#9DE8BC', ink: '#F1FFF5' },
  ];
  const platforms = [
    ['Mobile · iOS', 'iOS · Appearance · ', 'iOS · Account', 390],
    ['Mobile · Android', 'Android · Appearance · ', 'Android · Account', 390],
    ['Desktop · Windows', 'Desktop / Appearance · ', 'Desktop / Account and settings', 1200],
    ['Website · Desktop', 'Website · Desktop · Appearance · ', 'Website · Desktop · Account and receipts', 1440],
    ['Website · Phone', 'Website · Phone · Appearance · ', 'Website · Phone · Account and receipts', 390],
  ];
  const themed = (a, theme, x, y, w, value, to) => {
    button(a, x, y, w, value, { to, h: 46 });
    const unit = a.items.at(-1);
    unit.items[0].fill = theme.accent;
    unit.items[1].fill = theme.bg;
  };
  function thumbnail(a, x, y, w, theme, active, to) {
    box(a, x, y, w, 84, theme.panel, { r: 5, stroke: active ? theme.accent : c.line });
    box(a, x + 9, y + 10, w - 18, 30, theme.bg, { r: 3 });
    box(a, x + 16, y + 19, 34, 12, theme.accent, { r: 2 });
    text(a, x + 10, y + 49, theme.name, 14, theme.ink, { weight: 650 });
    if (active) text(a, x + w - 23, y + 50, '✓', 14, theme.accent, { weight: 700 });
    a.items.push({ type: 'unit', role: 'Theme preset', name: theme.name, x, y, w, h: 84, items: [], to });
  }
  function preview(a, theme, x, y, w, mobile) {
    const h = mobile ? 138 : 342;
    box(a, x, y, w, h, theme.panel, { r: 6, stroke: c.line });
    gameArt(a, x + 10, y + 10, mobile ? 76 : w - 20, mobile ? 75 : 159, mobile ? 'PUBG MOBILE' : 'VALORANT');
    text(a, x + (mobile ? 99 : 18), y + (mobile ? 20 : 190), mobile ? 'PUBG MOBILE' : 'VALORANT', mobile ? 20 : 31, theme.ink, { weight: 750 });
    pill(a, x + (mobile ? 98 : 19), y + (mobile ? 51 : 243), 'Route ready', { color: c.green, fill: '#1B3328', w: 93 });
    text(a, x + (mobile ? 197 : 128), y + (mobile ? 54 : 246), '58 ms', 17, theme.accent, { weight: 650, mono: true });
    themed(a, theme, x + 10, y + h - 53, w - 20, 'Play');
  }
  for (const [section, prefix, back, w] of platforms) {
    const mobile = w < 500;
    const margin = mobile ? 20 : 76;
    const h = mobile ? 962 : 845;
    const controls = mobile ? 350 : Math.min(w - 560, 610);
    const names = themes.map((theme) => prefix + theme.name);
    const errorName = prefix + 'Invalid color';
    const savedName = prefix + 'Theme saved';
    for (const [mode, theme] of [...themes.map((theme) => ['theme', theme]), ['error', themes[4]], ['saved', themes[4]]]) {
      const isCustom = theme.name === 'Custom';
      const a = board(mode === 'error' ? errorName : mode === 'saved' ? savedName : prefix + theme.name, w, h, section);
      a.bg = theme.bg;
      logo(a, margin, 35);
      button(a, w - margin - 114, 31, 114, 'Back', { kind: 'secondary', to: back, h: 42 });
      line(a, margin, 91, w - margin, 91);
      text(a, margin, 108, 'Appearance', mobile ? 36 : 53, theme.ink, { weight: 750 });
      text(a, margin, mobile ? 154 : 176, 'Make Flagg match your setup.', mobile ? 14 : 17, c.muted);
      const top = mobile ? 194 : 240;
      const gap = 10;
      const cell = (controls - gap) / 2;
      themes.slice(0, 4).forEach((preset, i) => {
        thumbnail(a, margin + (i % 2) * (cell + gap), top + Math.floor(i / 2) * 94,
          cell, preset, preset.name === theme.name, names[i]);
      });
      button(a, margin, top + 197, controls, 'Custom colors', { kind: 'secondary', to: names[4] });
      if (isCustom) {
        const colorFields = [
          ['Accent', mode === 'error' ? '#9DE8XC' : theme.accent, theme.accent, mode === 'error'],
          ['Canvas', theme.bg, theme.bg, false],
        ];
        colorFields.forEach(([title, hex, fill, invalid], i) => {
          const x = margin + i * (cell + gap);
          text(a, x, top + 257, title, 12, c.muted, { weight: 600 });
          box(a, x, top + 278, cell, 44, theme.panel, { r: 6, stroke: invalid ? c.red : c.line });
          box(a, x + 9, top + 289, 24, 22, fill, { r: 3 });
          text(a, x + 44, top + 291, hex, 13, theme.ink, { mono: true });
          a.items.push({ type: 'unit', role: 'Hex field', name: title, x, y: top + 278, w: cell, h: 44, items: [], to: mode === 'error' ? names[4] : errorName });
        });
        text(a, margin, top + 329, mode === 'error' ? 'Enter a six-digit hex color, such as #9DE8BC.' : 'Text color adjusts for contrast.', 12, mode === 'error' ? c.red : c.muted, { w: controls });
      } else {
        text(a, margin, top + 264, 'Selected · ' + theme.name, 14, theme.accent, { weight: 650 });
      }
      const px = mobile ? margin : margin + controls + 56;
      const py = mobile ? top + 378 : top;
      const pw = mobile ? controls : w - px - margin;
      label(a, px, py, 'LIVE PREVIEW');
      preview(a, theme, px, py + 22, pw, mobile);
      if (mode === 'saved') pill(a, px, mobile ? 836 : py + 385, 'Theme saved', { fill: '#1B3328', color: c.green, w: 108 });
      const applyY = mobile ? 765 : 645;
      if (mode === 'error') button(a, margin, applyY, controls, 'Apply theme', { kind: 'disabled' });
      else themed(a, theme, margin, applyY, controls, mode === 'saved' ? 'Done' : 'Apply theme', mode === 'saved' || !isCustom ? back : savedName);
      button(a, margin, applyY + 56, cell, 'Cancel', { kind: 'secondary', to: back });
      button(a, margin + cell + gap, applyY + 56, cell, 'Reset theme', { kind: 'secondary', to: names[0] });
    }
  }
}
