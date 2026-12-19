import React, { useEffect, useRef, useState } from 'react';
import {
  ActivityIndicator,
  Pressable,
  ScrollView,
  StatusBar,
  StyleSheet,
  Text,
  View,
} from 'react-native';
import { SafeAreaProvider, SafeAreaView } from 'react-native-safe-area-context';
import {
  fetchRelays,
  type Relay,
  routingOrigin,
} from './src/regions';

type Directory =
  | { status: 'idle' | 'loading' | 'error' }
  | { status: 'ready'; nodes: Relay[] };

function Dashboard() {
  const [directory, setDirectory] = useState<Directory>({ status: 'idle' });
  const pending = useRef<AbortController | null>(null);

  useEffect(() => {
    return () => {
      const controller = pending.current;
      pending.current = null;
      controller?.abort();
    };
  }, []);

  async function refresh() {
    if (!routingOrigin || pending.current) {
      return;
    }
    const controller = new AbortController();
    pending.current = controller;
    setDirectory({ status: 'loading' });
    try {
      const nodes = await fetchRelays(routingOrigin, controller);
      if (pending.current === controller) {
        setDirectory({ status: 'ready', nodes });
      }
    } catch {
      if (pending.current === controller) {
        setDirectory({ status: 'error' });
      }
    } finally {
      if (pending.current === controller) {
        pending.current = null;
      }
    }
  }

  const loading = directory.status === 'loading';
  return (
    <SafeAreaView style={styles.screen}>
      <StatusBar barStyle="light-content" />
      <ScrollView contentContainerStyle={styles.content}>
        <Text style={styles.wordmark}>Flagg</Text>
        <Text accessibilityRole="header" style={styles.title}>
          Built for smoother matches
        </Text>
        <Text style={styles.body}>
          Game optimization is in development for this device.
        </Text>
        <View style={styles.card}>
          <Text accessibilityRole="header" style={styles.heading}>
            Flagg network
          </Text>
          <Text style={styles.body}>
            See which network locations are reporting in.
          </Text>
          {routingOrigin ? (
            <Pressable
              accessibilityRole="button"
              accessibilityState={{ disabled: loading, busy: loading }}
              disabled={loading}
              onPress={refresh}
              style={styles.button}
            >
              <Text style={styles.buttonText}>Check network</Text>
            </Pressable>
          ) : (
            <Text style={styles.body}>Network status is unavailable in this build.</Text>
          )}
          {loading && <ActivityIndicator color="#bfb5ff" />}
          {directory.status === 'error' && (
            <Text accessibilityRole="alert" style={styles.body}>
              Couldn’t load network status. Try again.
            </Text>
          )}
          {directory.status === 'ready' &&
            (directory.nodes.length ? (
              directory.nodes.map(node => (
                <View style={styles.row} key={node.id}>
                  <Text style={styles.relay}>{node.label}</Text>
                  <Text style={styles.body}>
                    {node.agentReporting ? 'Reporting in' : 'Status unavailable'}
                  </Text>
                </View>
              ))
            ) : (
              <Text style={styles.body}>No network locations to show yet.</Text>
            ))}
        </View>
      </ScrollView>
    </SafeAreaView>
  );
}

export default function App() {
  return (
    <SafeAreaProvider>
      <Dashboard />
    </SafeAreaProvider>
  );
}

const styles = StyleSheet.create({
  screen: { flex: 1, backgroundColor: '#101116' },
  content: { padding: 24, gap: 14 },
  wordmark: {
    fontSize: 22,
    fontWeight: '800',
    color: '#bfb5ff',
    marginBottom: 22,
  },
  title: { fontSize: 34, fontWeight: '800', color: '#f3f4f8' },
  heading: { fontSize: 20, fontWeight: '700', color: '#f3f4f8' },
  body: { fontSize: 15, lineHeight: 22, color: '#c0c3ce' },
  card: {
    gap: 12,
    padding: 18,
    marginTop: 14,
    borderWidth: 1,
    borderColor: '#323540',
    borderRadius: 14,
    backgroundColor: '#1a1c25',
  },
  button: {
    minHeight: 48,
    borderRadius: 8,
    paddingHorizontal: 16,
    alignItems: 'center',
    justifyContent: 'center',
    alignSelf: 'flex-start',
    backgroundColor: '#bfb5ff',
  },
  buttonText: { fontSize: 15, color: '#171328', fontWeight: '700' },
  row: {
    flexDirection: 'row',
    flexWrap: 'wrap',
    alignItems: 'baseline',
    justifyContent: 'space-between',
    gap: 8,
    paddingTop: 8,
    borderTopWidth: 1,
    borderColor: '#323540',
  },
  relay: { fontSize: 16, fontWeight: '700', color: '#f3f4f8' },
});
