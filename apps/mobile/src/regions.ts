import { Platform } from 'react-native';
import configuration from './config.json';

declare const process: { env: { EXPO_PUBLIC_FLAGG_ROUTING_ORIGIN?: string } };

export interface Relay {
  id: string;
  region: string;
  label: string;
  agentReporting: boolean;
}

const localOrigin =
  Platform.OS === 'android' ? 'http://10.0.2.2:8081' : 'http://127.0.0.1:8081';

export const routingOrigin =
  process.env.EXPO_PUBLIC_FLAGG_ROUTING_ORIGIN ||
  configuration.routingOrigin ||
  (__DEV__ ? localOrigin : undefined);

export const routingScope = Platform.select({
  android: 'Selected game app',
  ios: 'Approved game destinations',
});

function isRelay(item: unknown): item is Relay {
  if (!item || typeof item !== 'object') {
    return false;
  }
  const relay = item as Partial<Relay>;
  return (
    typeof relay.id === 'string' &&
    typeof relay.region === 'string' &&
    typeof relay.label === 'string' &&
    typeof relay.agentReporting === 'boolean'
  );
}

export async function fetchRelays(
  origin: string,
  controller: AbortController,
): Promise<Relay[]> {
  if (!__DEV__ && !origin.startsWith('https://')) {
    throw new Error('A release build requires an HTTPS routing origin.');
  }
  const timeout = setTimeout(() => controller.abort(), 5000);
  try {
    const response = await fetch(origin.replace(/\/$/, '') + '/v1/regions', {
      signal: controller.signal,
      headers: { Accept: 'application/json' },
    });
    if (!response.ok) {
      throw new Error('The relay directory is unavailable.');
    }
    const data: unknown = await response.json();
    if (
      !data ||
      typeof data !== 'object' ||
      !('nodes' in data) ||
      !Array.isArray(data.nodes) ||
      !data.nodes.every(isRelay)
    ) {
      throw new Error('Invalid relay directory response.');
    }
    return data.nodes;
  } finally {
    clearTimeout(timeout);
  }
}
