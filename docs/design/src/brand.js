// Outlined artwork shared by the Figma importer, design previews and asset exports.
const flaggBrand = {
  lime: '#D8FB55',
  ink: '#101113',
  white: '#EEF0F3',
  corner: 14,
  mark: 'M25 15H54L47 26H31L26 33H43L36 43H20L15 51H6Z M44 41H54L48 51H37Z',
  wordmark: 'M0 0H24L21 6H7V13H19V19H7V32H0Z M29 0H36V26H50V32H29Z M53 32L64 0H72L83 32H75L73 25H62L60 32Z M64 19H71L67.5 7Z M95 0H108L114 6L109 11L105 6H98L93 11V21L98 26H105L109 22V20H101V14H116V24L108 32H95L86 24V8Z M131 0H144L150 6L145 11L141 6H134L129 11V21L134 26H141L145 22V20H137V14H152V24L144 32H131L122 24V8Z',
};

const flaggLogoVariants = {
  dark: { badge: flaggBrand.lime, foreground: flaggBrand.ink, word: flaggBrand.white },
  light: { badge: flaggBrand.lime, foreground: flaggBrand.ink, word: flaggBrand.ink },
  white: { foreground: '#FFFFFF', word: '#FFFFFF' },
  black: { foreground: '#000000', word: '#000000' },
};

function flaggLogoSvg({ size = 64, variant = 'dark', kind = 'lockup', square = false } = {}) {
  const { badge, foreground, word } = flaggLogoVariants[variant];
  const width = kind === 'lockup' ? 230 : kind === 'wordmark' ? 152 : 64;
  const height = kind === 'wordmark' ? 32 : 64;
  const mark = kind === 'wordmark' ? '' : [
    badge ? `<rect width="64" height="64" rx="${square ? 0 : flaggBrand.corner}" fill="${badge}"/>` : '',
    `<path fill="${foreground}" d="${flaggBrand.mark}"/>`,
  ].join('');
  const wordmark = kind === 'mark' ? '' : `<path${kind === 'lockup' ? ' transform="translate(78 16)"' : ''} fill="${word}" fill-rule="evenodd" d="${flaggBrand.wordmark}"/>`;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${width * size / height}" height="${size}" viewBox="0 0 ${width} ${height}">${mark}${wordmark}</svg>`;
}
