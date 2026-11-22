import fs from 'node:fs';
const contract=JSON.parse(fs.readFileSync(new URL('../docs/product/contract.json',import.meta.url)));
fs.writeFileSync(new URL('../docs/design/src/contract.js',import.meta.url),'// Generated from docs/product/contract.json; run node scripts/sync-contract.mjs.\nconst productContract = '+JSON.stringify(contract,null,2)+';\n');
fs.writeFileSync(new URL('../web/src/lib/product-contract.json',import.meta.url),JSON.stringify(contract,null,2)+'\n');
fs.writeFileSync(new URL('../backend/platform_api/product-contract.json',import.meta.url),JSON.stringify(contract,null,2)+'\n');
console.log('Shared product contract synchronized.');
