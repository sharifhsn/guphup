import { LinearGradient } from 'expo-linear-gradient';
import { ReactNode } from 'react';
import { ScrollView, StyleSheet, useWindowDimensions, View } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { colors } from '../theme';

type Props = {
  children: ReactNode;
  scroll?: boolean;
  contentStyle?: object;
};

export function ScreenShell({ children, scroll = true, contentStyle }: Props) {
  const { width } = useWindowDimensions();
  const horizontalPadding = width >= 1100 ? 46 : width >= 700 ? 30 : 18;
  const content = (
    <View style={[styles.content, { paddingHorizontal: horizontalPadding }, contentStyle]}>{children}</View>
  );

  return (
    <LinearGradient colors={[colors.ink, '#091827', '#07111F']} style={styles.root}>
      <View style={styles.glowAmber} />
      <View style={styles.glowBlue} />
      <SafeAreaView style={styles.safe} edges={['top', 'left', 'right']}>
        {scroll ? (
          <ScrollView
            keyboardShouldPersistTaps="handled"
            showsVerticalScrollIndicator={false}
            contentContainerStyle={styles.scrollContent}
          >
            {content}
          </ScrollView>
        ) : (
          content
        )}
      </SafeAreaView>
    </LinearGradient>
  );
}

const styles = StyleSheet.create({
  root: {
    flex: 1,
    backgroundColor: colors.ink,
  },
  safe: {
    flex: 1,
  },
  content: {
    width: '100%',
    maxWidth: 1240,
    alignSelf: 'center',
    paddingBottom: 46,
  },
  scrollContent: {
    flexGrow: 1,
  },
  glowAmber: {
    position: 'absolute',
    top: -180,
    right: -180,
    width: 430,
    height: 430,
    borderRadius: 230,
    backgroundColor: 'rgba(245,138,54,0.10)',
  },
  glowBlue: {
    position: 'absolute',
    bottom: -210,
    left: -190,
    width: 500,
    height: 500,
    borderRadius: 260,
    backgroundColor: 'rgba(112,200,255,0.06)',
  },
});
