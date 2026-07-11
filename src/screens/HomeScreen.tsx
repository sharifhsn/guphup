import { MaterialCommunityIcons } from '@expo/vector-icons';
import { LinearGradient } from 'expo-linear-gradient';
import { Pressable, StyleSheet, Text, useWindowDimensions, View } from 'react-native';
import { ActionCard } from '../components/ActionCard';
import { AppHeader } from '../components/AppHeader';
import { CallCard } from '../components/CallCard';
import { ScreenShell } from '../components/ScreenShell';
import { Waveform } from '../components/Waveform';
import { liveCalls, totalLiveParticipants } from '../data/calls';
import { colors, font, radii, shadow } from '../theme';
import { Call } from '../types';

type Props = {
  onJoin: () => void;
  onStart: () => void;
  onAdvertise: () => void;
  onOpenCall: (call: Call) => void;
  onProfile: () => void;
};

export function HomeScreen({ onJoin, onStart, onAdvertise, onOpenCall, onProfile }: Props) {
  const { width } = useWindowDimensions();
  const desktop = width >= 900;

  return (
    <ScreenShell>
      <AppHeader onProfile={onProfile} />

      <View style={[styles.hero, desktop && styles.heroDesktop]}>
        <View style={styles.heroCopy}>
          <View style={styles.eyebrow}>
            <View style={styles.liveDot} />
            <Text style={styles.eyebrowText}>{liveCalls.length} CALLS LIVE NOW</Text>
          </View>
          <Text style={[styles.heroTitle, desktop && styles.heroTitleDesktop]}>
            Conversations worth{desktop ? '\n' : ' '}joining.
          </Text>
          <Text style={styles.heroBody}>
            Start a call from anywhere. Join people who have something meaningful to say. Hear just seven seconds
            of sponsorship every seven minutes.
          </Text>
          <View style={styles.heroStats}>
            <View>
              <Text style={styles.statNumber}>{new Intl.NumberFormat('en-US').format(totalLiveParticipants)}</Text>
              <Text style={styles.statLabel}>PEOPLE LISTENING</Text>
            </View>
            <View style={styles.statDivider} />
            <View>
              <Text style={styles.statNumber}>12</Text>
              <Text style={styles.statLabel}>LANGUAGES TODAY</Text>
            </View>
          </View>
        </View>

        <LinearGradient
          colors={['#17304A', '#102238']}
          start={{ x: 0, y: 0 }}
          end={{ x: 1, y: 1 }}
          style={[styles.nowPlaying, shadow]}
        >
          <View style={styles.nowTop}>
            <Text style={styles.nowLabel}>MOST ACTIVE CALL</Text>
            <View style={styles.participantPill}>
              <MaterialCommunityIcons name="account-multiple" size={14} color={colors.cream} />
              <Text style={styles.participantPillText}>{liveCalls[0].participants}</Text>
            </View>
          </View>
          <View style={[styles.bigAvatar, { borderColor: liveCalls[0].accent }]}>
            <Text style={styles.bigAvatarText}>{liveCalls[0].hostInitials}</Text>
            <View style={styles.onAirDot} />
          </View>
          <Waveform color={liveCalls[0].accent} />
          <Text style={styles.nowTitle}>{liveCalls[0].title}</Text>
          <Text style={styles.nowHost}>Hosted by {liveCalls[0].host}</Text>
          <Pressable onPress={() => onOpenCall(liveCalls[0])} style={styles.listenButton}>
            <MaterialCommunityIcons name="headphones" size={18} color={colors.ink} />
            <Text style={styles.listenButtonText}>Listen now</Text>
          </Pressable>
          <View style={styles.sevenSeven}>
            <Text style={styles.sevenSevenNumber}>7</Text>
            <View>
              <Text style={styles.sevenSevenTitle}>SECONDS</Text>
              <Text style={styles.sevenSevenSub}>every 7 minutes</Text>
            </View>
          </View>
        </LinearGradient>
      </View>

      <View style={styles.actions}>
        <ActionCard
          icon="headphones"
          title="Join a Call"
          description="Discover live conversations and listen instantly."
          accent={colors.mint}
          onPress={onJoin}
        />
        <ActionCard
          icon="microphone-plus"
          title="Start a Call"
          description="Choose a topic, duration and invite the world."
          accent={colors.amber}
          onPress={onStart}
        />
        <ActionCard
          icon="bullhorn-outline"
          title="Advertise on a Call"
          description="Reach attentive audiences in seven seconds."
          accent={colors.sky}
          onPress={onAdvertise}
        />
      </View>

      <View style={styles.sectionHeader}>
        <View>
          <Text style={styles.sectionEyebrow}>HAPPENING NOW</Text>
          <Text style={styles.sectionTitle}>Top live calls</Text>
        </View>
        <Pressable onPress={onJoin} style={styles.seeAll}>
          <Text style={styles.seeAllText}>See all</Text>
          <MaterialCommunityIcons name="arrow-right" size={17} color={colors.amber} />
        </Pressable>
      </View>

      <View style={[styles.callGrid, desktop && styles.callGridDesktop]}>
        {liveCalls.slice(0, desktop ? 3 : 4).map((call, index) => (
          <View key={call.id} style={desktop ? styles.callGridItem : styles.callListItem}>
            <CallCard call={call} featured={desktop && index === 0} onPress={onOpenCall} />
          </View>
        ))}
      </View>
    </ScreenShell>
  );
}

const styles = StyleSheet.create({
  hero: {
    marginTop: 34,
    gap: 34,
  },
  heroDesktop: {
    minHeight: 440,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 70,
  },
  heroCopy: {
    flex: 1.15,
  },
  eyebrow: {
    alignSelf: 'flex-start',
    height: 29,
    paddingHorizontal: 11,
    borderRadius: radii.pill,
    flexDirection: 'row',
    gap: 7,
    alignItems: 'center',
    backgroundColor: 'rgba(255,114,94,0.12)',
    borderWidth: 1,
    borderColor: 'rgba(255,114,94,0.20)',
  },
  liveDot: {
    width: 7,
    height: 7,
    borderRadius: 5,
    backgroundColor: colors.coral,
  },
  eyebrowText: {
    color: colors.coral,
    fontFamily: font.bold,
    fontSize: 10,
    letterSpacing: 1.5,
  },
  heroTitle: {
    marginTop: 22,
    maxWidth: 700,
    color: colors.cream,
    fontFamily: font.display,
    fontSize: 42,
    lineHeight: 46,
    letterSpacing: -1.8,
  },
  heroTitleDesktop: {
    fontSize: 66,
    lineHeight: 68,
    letterSpacing: -3.4,
  },
  heroBody: {
    marginTop: 20,
    maxWidth: 610,
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 16,
    lineHeight: 25,
  },
  heroStats: {
    marginTop: 30,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 24,
  },
  statNumber: {
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 22,
  },
  statLabel: {
    marginTop: 2,
    color: colors.muted,
    fontFamily: font.bold,
    fontSize: 8,
    letterSpacing: 1.2,
  },
  statDivider: {
    width: 1,
    height: 35,
    backgroundColor: colors.borderStrong,
  },
  nowPlaying: {
    position: 'relative',
    overflow: 'hidden',
    flex: 0.85,
    minHeight: 410,
    padding: 25,
    borderRadius: radii.xl,
    borderWidth: 1,
    borderColor: colors.borderStrong,
    alignItems: 'center',
  },
  nowTop: {
    width: '100%',
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
  },
  nowLabel: {
    color: colors.muted,
    fontFamily: font.bold,
    fontSize: 9,
    letterSpacing: 1.6,
  },
  participantPill: {
    height: 29,
    paddingHorizontal: 10,
    borderRadius: radii.pill,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 5,
    backgroundColor: 'rgba(255,255,255,0.08)',
  },
  participantPillText: {
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 11,
  },
  bigAvatar: {
    position: 'relative',
    marginTop: 22,
    width: 82,
    height: 82,
    borderRadius: 28,
    borderWidth: 2,
    backgroundColor: colors.navy,
    alignItems: 'center',
    justifyContent: 'center',
  },
  bigAvatarText: {
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 23,
  },
  onAirDot: {
    position: 'absolute',
    right: -3,
    bottom: 5,
    width: 15,
    height: 15,
    borderRadius: 9,
    borderWidth: 3,
    borderColor: colors.panel,
    backgroundColor: colors.mint,
  },
  nowTitle: {
    marginTop: 12,
    maxWidth: 360,
    color: colors.cream,
    fontFamily: font.bold,
    textAlign: 'center',
    fontSize: 21,
    lineHeight: 27,
    letterSpacing: -0.5,
  },
  nowHost: {
    marginTop: 5,
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 12,
  },
  listenButton: {
    marginTop: 20,
    height: 47,
    paddingHorizontal: 22,
    borderRadius: radii.md,
    backgroundColor: colors.cream,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 8,
  },
  listenButtonText: {
    color: colors.ink,
    fontFamily: font.bold,
    fontSize: 14,
  },
  sevenSeven: {
    position: 'absolute',
    right: 17,
    bottom: 15,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 7,
    opacity: 0.75,
  },
  sevenSevenNumber: {
    color: colors.amber,
    fontFamily: font.display,
    fontSize: 29,
    lineHeight: 32,
  },
  sevenSevenTitle: {
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 7,
    letterSpacing: 1,
  },
  sevenSevenSub: {
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 7,
  },
  actions: {
    marginTop: 48,
    flexDirection: 'row',
    flexWrap: 'wrap',
    gap: 14,
  },
  sectionHeader: {
    marginTop: 58,
    marginBottom: 22,
    flexDirection: 'row',
    alignItems: 'flex-end',
    justifyContent: 'space-between',
  },
  sectionEyebrow: {
    color: colors.amber,
    fontFamily: font.bold,
    fontSize: 9,
    letterSpacing: 1.7,
  },
  sectionTitle: {
    marginTop: 4,
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 28,
    letterSpacing: -0.8,
  },
  seeAll: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 6,
    paddingVertical: 8,
  },
  seeAllText: {
    color: colors.amber,
    fontFamily: font.bold,
    fontSize: 12,
  },
  callGrid: {
    gap: 14,
  },
  callGridDesktop: {
    flexDirection: 'row',
    alignItems: 'stretch',
  },
  callGridItem: {
    flex: 1,
  },
  callListItem: {
    minHeight: 248,
  },
});
