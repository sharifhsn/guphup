import * as Haptics from 'expo-haptics';
import { StatusBar } from 'expo-status-bar';
import { useEffect, useState } from 'react';
import { Platform, StyleSheet, View } from 'react-native';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import { Toast } from './src/components/Toast';
import { AdvertiseScreen } from './src/screens/AdvertiseScreen';
import { CallDetailsScreen } from './src/screens/CallDetailsScreen';
import { DiscoverScreen } from './src/screens/DiscoverScreen';
import { HomeScreen } from './src/screens/HomeScreen';
import { LiveCallScreen } from './src/screens/LiveCallScreen';
import { ScheduledScreen } from './src/screens/ScheduledScreen';
import { StartCallScreen } from './src/screens/StartCallScreen';
import { AppRoute, Call } from './src/types';

export default function App() {
  const [route, setRoute] = useState<AppRoute>({ name: 'home' });
  const [returnRoute, setReturnRoute] = useState<'home' | 'discover'>('home');
  const [toast, setToast] = useState<string>();

  useEffect(() => {
    if (!toast) return;
    const timer = setTimeout(() => setToast(undefined), 3600);
    return () => clearTimeout(timer);
  }, [toast]);

  const navigate = (next: AppRoute) => {
    if (Platform.OS !== 'web') void Haptics.selectionAsync();
    setRoute(next);
  };

  const notify = (message: string) => {
    if (Platform.OS !== 'web') void Haptics.notificationAsync(Haptics.NotificationFeedbackType.Success);
    setToast(message);
  };

  const openCall = (call: Call) => {
    setReturnRoute(route.name === 'discover' ? 'discover' : 'home');
    navigate({ name: 'details', call });
  };

  const renderRoute = () => {
    switch (route.name) {
      case 'discover':
        return (
          <DiscoverScreen
            onBack={() => navigate({ name: 'home' })}
            onOpenCall={openCall}
            onProfile={() => notify('Profile and host verification are coming in the account module.')}
          />
        );
      case 'start':
        return (
          <StartCallScreen
            onBack={() => navigate({ name: 'home' })}
            onProfile={() => notify('Profile and host verification are coming in the account module.')}
            onCreate={(call, startNow) =>
              navigate(startNow ? { name: 'live', call, role: 'host' } : { name: 'scheduled', call })
            }
          />
        );
      case 'advertise':
        return (
          <AdvertiseScreen
            onBack={() => navigate({ name: 'home' })}
            onProfile={() => notify('Advertiser identity and billing will live in the account module.')}
            onComplete={(message) => {
              navigate({ name: 'home' });
              notify(message);
            }}
          />
        );
      case 'details':
        return (
          <CallDetailsScreen
            call={route.call}
            onBack={() => navigate({ name: returnRoute })}
            onJoin={(call) => navigate({ name: 'live', call, role: 'listener' })}
            onNotify={notify}
            onProfile={() => notify('Profile and host verification are coming in the account module.')}
          />
        );
      case 'live':
        return (
          <LiveCallScreen
            call={route.call}
            role={route.role}
            onLeave={() => {
              navigate({ name: 'home' });
              notify(route.role === 'host' ? 'Your call has ended.' : 'You left the call.');
            }}
            onNotify={notify}
          />
        );
      case 'scheduled':
        return (
          <ScheduledScreen
            call={route.call}
            onHome={() => navigate({ name: 'home' })}
            onNotify={notify}
            onProfile={() => notify('Profile and host verification are coming in the account module.')}
          />
        );
      default:
        return (
          <HomeScreen
            onJoin={() => navigate({ name: 'discover' })}
            onStart={() => navigate({ name: 'start' })}
            onAdvertise={() => navigate({ name: 'advertise' })}
            onOpenCall={openCall}
            onProfile={() => notify('Profile and host verification are coming in the account module.')}
          />
        );
    }
  };

  return (
    <SafeAreaProvider>
      <View style={styles.container}>
        {renderRoute()}
        <Toast message={toast} />
        <StatusBar style="light" />
      </View>
    </SafeAreaProvider>
  );
}

const styles = StyleSheet.create({
  container: {
    flex: 1,
    backgroundColor: '#07111F',
  },
});
