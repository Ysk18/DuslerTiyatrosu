import type { HealthResponse } from '@solaris/api-types';
import { StatusBar } from 'expo-status-bar';
import { useEffect, useState } from 'react';
import { StyleSheet, Text, View } from 'react-native';

// A phone cannot reach "localhost" of your computer: set EXPO_PUBLIC_API_URL in apps/mobile/.env
// to http://<your computer's LAN IP>:8080 (see .env.example).
const API_URL = process.env.EXPO_PUBLIC_API_URL ?? 'http://localhost:8080';

type State = { kind: 'loading' } | { kind: 'ok'; health: HealthResponse } | { kind: 'error' };

export default function App() {
  const [state, setState] = useState<State>({ kind: 'loading' });

  useEffect(() => {
    fetch(`${API_URL}/api/health`)
      .then((response) => response.json() as Promise<HealthResponse>)
      .then((health) => setState({ kind: 'ok', health }))
      .catch(() => setState({ kind: 'error' }));
  }, []);

  return (
    <View style={styles.container}>
      <Text style={styles.title}>Solaris</Text>
      <Text style={styles.status}>
        API: {state.kind === 'loading' && 'checking...'}
        {state.kind === 'error' && `unreachable (${API_URL})`}
        {state.kind === 'ok' && `${state.health.status} (database: ${state.health.database})`}
      </Text>
      <StatusBar style="light" />
    </View>
  );
}

const styles = StyleSheet.create({
  container: {
    flex: 1,
    backgroundColor: '#0a0a0a',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 16,
  },
  title: {
    color: '#f5f5f5',
    fontSize: 40,
    fontWeight: 'bold',
  },
  status: {
    color: '#a3a3a3',
  },
});
