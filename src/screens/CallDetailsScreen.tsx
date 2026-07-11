import { MaterialCommunityIcons } from '@expo/vector-icons';
import { LinearGradient } from 'expo-linear-gradient';
import { StyleSheet, Text, useWindowDimensions, View } from 'react-native';
import { AppHeader } from '../components/AppHeader';
import { PrimaryButton } from '../components/PrimaryButton';
import { ScreenShell } from '../components/ScreenShell';
import { Waveform } from '../components/Waveform';
import { addCallToCalendar } from '../services/calendar';
import { colors, font, radii } from '../theme';
import { Call } from '../types';

type Props = {
  call: Call;
  onBack: () => void;
  onJoin: (call: Call) => void;
  onNotify: (message: string) => void;
  onProfile: () => void;
};

export function CallDetailsScreen({ call, onBack, onJoin, onNotify, onProfile }: Props) {
  const { width } = useWindowDimensions();
  const desktop = width >= 860;

  const saveCalendar = async () => {
    const startDate = call.scheduledAt ? new Date(call.scheduledAt) : new Date();
    const endDate = new Date(startDate.getTime() + call.minutesRemaining * 60_000);
    const result = await addCallToCalendar({
      title: `${call.title} — ${call.host}`,
      description: `${call.description}\nHosted by ${call.host} on GupHup Live.`,
      startDate,
      endDate,
      url: `https://guphup.live/calls/${call.id}`,
    });
    onNotify(result.message);
  };

  return (
    <ScreenShell>
      <AppHeader title="Call details" onBack={onBack} onProfile={onProfile} />
      <View style={[styles.layout, desktop && styles.layoutDesktop]}>
        <LinearGradient
          colors={[`${call.accent}22`, colors.panel, colors.panel]}
          start={{ x: 0, y: 0 }}
          end={{ x: 1, y: 0.8 }}
          style={styles.mainCard}
        >
          <View style={styles.badges}>
            <View style={styles.liveBadge}>
              <View style={styles.liveDot} />
              <Text style={styles.liveText}>{call.status === 'live' ? 'LIVE NOW' : 'UPCOMING'}</Text>
            </View>
            <View style={styles.categoryBadge}>
              <Text style={styles.categoryText}>{call.category}</Text>
            </View>
            {call.sponsored && (
              <View style={styles.sponsorBadge}>
                <MaterialCommunityIcons name="bullhorn-outline" size={14} color={colors.amber} />
                <Text style={styles.sponsorText}>SPONSORED CALL</Text>
              </View>
            )}
          </View>

          <Text style={styles.title}>{call.title}</Text>
          <Text style={styles.description}>{call.description}</Text>

          <View style={styles.hostBlock}>
            <View style={[styles.hostAvatar, { borderColor: call.accent }]}>
              <Text style={styles.hostInitials}>{call.hostInitials}</Text>
              <View style={styles.onlineDot} />
            </View>
            <View style={styles.hostCopy}>
              <Text style={styles.hostLabel}>HOSTED BY</Text>
              <View style={styles.hostNameRow}>
                <Text style={styles.hostName}>{call.host}</Text>
                {call.verified && <MaterialCommunityIcons name="check-decagram" size={17} color={colors.sky} />}
              </View>
              <Text style={styles.hostRole}>{call.hostRole}</Text>
            </View>
          </View>

          <View style={styles.metrics}>
            <View style={styles.metric}>
              <MaterialCommunityIcons name="account-multiple" size={21} color={call.accent} />
              <Text style={styles.metricValue}>{call.participants}</Text>
              <Text style={styles.metricLabel}>listening</Text>
            </View>
            <View style={styles.metricDivider} />
            <View style={styles.metric}>
              <MaterialCommunityIcons name="clock-outline" size={21} color={call.accent} />
              <Text style={styles.metricValue}>{call.minutesRemaining}</Text>
              <Text style={styles.metricLabel}>minutes left</Text>
            </View>
            <View style={styles.metricDivider} />
            <View style={styles.metric}>
              <MaterialCommunityIcons name="translate" size={21} color={call.accent} />
              <Text style={styles.metricValueSmall}>{call.language}</Text>
              <Text style={styles.metricLabel}>language</Text>
            </View>
          </View>

          <View style={styles.actions}>
            <PrimaryButton
              label={call.status === 'live' ? 'Join this call' : 'Reserve my place'}
              icon={call.status === 'live' ? 'headphones' : 'calendar-check'}
              onPress={() => onJoin(call)}
              style={styles.primaryAction}
            />
            <PrimaryButton label="Add to calendar" icon="calendar-plus" onPress={saveCalendar} variant="outline" />
          </View>
        </LinearGradient>

        <View style={styles.sidebar}>
          <View style={styles.audioCard}>
            <Text style={styles.sideEyebrow}>NOW SPEAKING</Text>
            <View style={styles.speakerAvatar}>
              <Text style={styles.speakerInitials}>{call.hostInitials}</Text>
            </View>
            <Waveform color={call.accent} />
            <Text style={styles.speakerName}>{call.host}</Text>
            <Text style={styles.speakerRole}>{call.hostRole}</Text>
          </View>

          <View style={styles.sponsorPolicy}>
            <View style={styles.policyTop}>
              <View style={styles.sevenCircle}>
                <Text style={styles.sevenNumber}>7</Text>
              </View>
              <View style={styles.policyCopy}>
                <Text style={styles.policyTitle}>The 7/7 promise</Text>
                <Text style={styles.policySubtitle}>Only 7 seconds every 7 minutes</Text>
              </View>
            </View>
            <Text style={styles.policyBody}>
              Sponsorships are announced clearly and placed at natural pauses. No long interruptions. No hidden ads.
            </Text>
            {call.sponsored && (
              <View style={styles.currentSponsor}>
                <Text style={styles.currentSponsorLabel}>TODAY’S SPONSOR</Text>
                <Text style={styles.currentSponsorName}>{call.sponsor}</Text>
              </View>
            )}
          </View>
        </View>
      </View>
    </ScreenShell>
  );
}

const styles = StyleSheet.create({
  layout: {
    marginTop: 30,
    gap: 18,
  },
  layoutDesktop: {
    marginTop: 50,
    flexDirection: 'row',
    alignItems: 'flex-start',
    gap: 22,
  },
  mainCard: {
    flex: 1.45,
    padding: 26,
    borderRadius: radii.xl,
    borderWidth: 1,
    borderColor: colors.borderStrong,
  },
  badges: {
    flexDirection: 'row',
    alignItems: 'center',
    flexWrap: 'wrap',
    gap: 8,
  },
  liveBadge: {
    height: 26,
    paddingHorizontal: 10,
    borderRadius: radii.pill,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 6,
    backgroundColor: 'rgba(255,114,94,0.14)',
  },
  liveDot: {
    width: 7,
    height: 7,
    borderRadius: 5,
    backgroundColor: colors.coral,
  },
  liveText: {
    color: colors.coral,
    fontFamily: font.bold,
    fontSize: 9,
    letterSpacing: 1.2,
  },
  categoryBadge: {
    height: 26,
    paddingHorizontal: 10,
    borderRadius: radii.pill,
    backgroundColor: 'rgba(255,255,255,0.06)',
    justifyContent: 'center',
  },
  categoryText: {
    color: colors.creamMuted,
    fontFamily: font.medium,
    fontSize: 10,
  },
  sponsorBadge: {
    marginLeft: 'auto',
    flexDirection: 'row',
    alignItems: 'center',
    gap: 6,
  },
  sponsorText: {
    color: colors.amber,
    fontFamily: font.bold,
    fontSize: 9,
    letterSpacing: 1,
  },
  title: {
    marginTop: 28,
    maxWidth: 760,
    color: colors.cream,
    fontFamily: font.display,
    fontSize: 40,
    lineHeight: 46,
    letterSpacing: -1.7,
  },
  description: {
    marginTop: 16,
    maxWidth: 720,
    color: colors.creamMuted,
    fontFamily: font.regular,
    fontSize: 15,
    lineHeight: 24,
  },
  hostBlock: {
    marginTop: 30,
    paddingTop: 25,
    borderTopWidth: 1,
    borderTopColor: colors.border,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 14,
  },
  hostAvatar: {
    position: 'relative',
    width: 58,
    height: 58,
    borderRadius: 20,
    borderWidth: 1.5,
    backgroundColor: colors.navy,
    alignItems: 'center',
    justifyContent: 'center',
  },
  hostInitials: {
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 16,
  },
  onlineDot: {
    position: 'absolute',
    right: -3,
    bottom: 3,
    width: 14,
    height: 14,
    borderRadius: 8,
    borderWidth: 3,
    borderColor: colors.panel,
    backgroundColor: colors.mint,
  },
  hostCopy: {
    flex: 1,
  },
  hostLabel: {
    color: colors.muted,
    fontFamily: font.bold,
    fontSize: 8,
    letterSpacing: 1.3,
  },
  hostNameRow: {
    marginTop: 3,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 6,
  },
  hostName: {
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 16,
  },
  hostRole: {
    marginTop: 2,
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 11,
  },
  metrics: {
    marginTop: 28,
    padding: 18,
    borderRadius: radii.lg,
    backgroundColor: 'rgba(7,17,31,0.46)',
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-around',
  },
  metric: {
    flex: 1,
    alignItems: 'center',
    gap: 3,
  },
  metricValue: {
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 20,
  },
  metricValueSmall: {
    color: colors.cream,
    fontFamily: font.bold,
    textAlign: 'center',
    fontSize: 12,
  },
  metricLabel: {
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 9,
  },
  metricDivider: {
    width: 1,
    height: 43,
    backgroundColor: colors.border,
  },
  actions: {
    marginTop: 24,
    flexDirection: 'row',
    flexWrap: 'wrap',
    gap: 10,
  },
  primaryAction: {
    minWidth: 190,
  },
  sidebar: {
    flex: 0.72,
    gap: 16,
  },
  audioCard: {
    minHeight: 260,
    padding: 22,
    borderRadius: radii.xl,
    borderWidth: 1,
    borderColor: colors.border,
    backgroundColor: colors.panel,
    alignItems: 'center',
  },
  sideEyebrow: {
    alignSelf: 'flex-start',
    color: colors.muted,
    fontFamily: font.bold,
    fontSize: 8,
    letterSpacing: 1.5,
  },
  speakerAvatar: {
    marginTop: 16,
    width: 68,
    height: 68,
    borderRadius: 24,
    backgroundColor: colors.cream,
    alignItems: 'center',
    justifyContent: 'center',
  },
  speakerInitials: {
    color: colors.ink,
    fontFamily: font.bold,
    fontSize: 19,
  },
  speakerName: {
    marginTop: 6,
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 15,
  },
  speakerRole: {
    marginTop: 3,
    color: colors.muted,
    fontFamily: font.regular,
    textAlign: 'center',
    fontSize: 10,
  },
  sponsorPolicy: {
    padding: 20,
    borderRadius: radii.lg,
    borderWidth: 1,
    borderColor: 'rgba(255,181,71,0.22)',
    backgroundColor: 'rgba(255,181,71,0.07)',
  },
  policyTop: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  sevenCircle: {
    width: 42,
    height: 42,
    borderRadius: 15,
    backgroundColor: colors.amber,
    alignItems: 'center',
    justifyContent: 'center',
  },
  sevenNumber: {
    color: colors.ink,
    fontFamily: font.display,
    fontSize: 23,
  },
  policyCopy: {
    flex: 1,
  },
  policyTitle: {
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 14,
  },
  policySubtitle: {
    marginTop: 2,
    color: colors.amber,
    fontFamily: font.medium,
    fontSize: 9,
  },
  policyBody: {
    marginTop: 13,
    color: colors.creamMuted,
    fontFamily: font.regular,
    fontSize: 11,
    lineHeight: 17,
  },
  currentSponsor: {
    marginTop: 15,
    paddingTop: 13,
    borderTopWidth: 1,
    borderTopColor: 'rgba(255,181,71,0.18)',
  },
  currentSponsorLabel: {
    color: colors.muted,
    fontFamily: font.bold,
    fontSize: 7,
    letterSpacing: 1.2,
  },
  currentSponsorName: {
    marginTop: 3,
    color: colors.amber,
    fontFamily: font.bold,
    fontSize: 13,
  },
});
