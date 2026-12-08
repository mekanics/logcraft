// schema.org data, content book 7.5. No rating, no reviews: there are none.
import { repoUrl } from './site';

export function softwareApplication(version: string) {
  return {
    '@type': 'SoftwareApplication',
    name: 'logcraft',
    softwareVersion: version,
    applicationCategory: 'DeveloperApplication',
    operatingSystem: 'Linux, macOS, Windows',
    license: 'https://opensource.org/licenses/MIT',
    codeRepository: repoUrl,
    offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
  };
}
