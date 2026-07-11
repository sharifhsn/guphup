import { MaterialCommunityIcons } from '@expo/vector-icons';
import { useEffect, useState } from 'react';
import { Pressable, ScrollView, StyleSheet, Text, useWindowDimensions, View } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { BrandMark } from '../components/BrandMark';
import { Waveform } from '../components/Waveform';
import { colors, font, radii } from '../theme';
import { Call } from '../types';

type Props = {
  call: Call;
  role: 'host' | 'listener';
  onLeave: () => void;
  onNotify: (message: string) => void;
};

const participantPalette = [colors.amber, colors.sky, colors.mint, colors.purple, colors.coral];

export function LiveCallScreen({ call, role, onLeave, onNotify }: Props) {
  const { width } = useWindowDimensions();
  const desktop = width >= 850;
  const [muted, setMuted] = useState(role === 'listener');
  const [handRaised, setHandRaised] = useState(false);
  const [sponsorSeconds, setSponsorSeconds] = useState(0);
  const [nextSponsor, setNextSponsor] = useState(7 * 60);

  useEffect(() => {
    const interval = setInterval(() => setNextSponsor((seconds) => Math.max(0, seconds - 1)), 1000);
    return () => clearInterval(interval);
  }, []);

  useEffect(() => {
    if (sponsorSeconds <= 0) return;
    const interval = setInterval(() => {
      setSponsorSeconds((seconds) => {
        if (seconds <= 1) {
          setNextSponsor(7 * 60);
          return 0;
        }
        return seconds - 1;
      });
    }, 1000);
    return () => clearInterval(interval);
  }, [sponsorSeconds]);

  const formatTimer = (seconds: number) => {
    const minutes = Math.floor(seconds / 60);
    const remainder = seconds % 60;
    return `${minutes}:${String(remainder).padStart(2, '0')}`;
  };

  const toggleHand = () => {
    setHandRaised((raised) => !raised);
    onNotify(handRaised ? 'Your hand is lowered.' : 'Your hand is raised. The host can invite you to speak.');
  };

  return (
    <View style={styles.root}>
      <View style={styles.glow} />
      <SafeAreaView style={styles.safe}>
        <View style={styles.topBar}>
          <BrandMark compact />
          <View style={styles.liveBadge}>
            <View style={styles.liveDot} />
            <Text style={styles.liveText}>LIVE</Text>
            <Text style={styles.liveTime}>{call.durationMinutes - call.minutesRemaining + 1}:24</Text>
          </View>
          <Pressable accessibilityLabel="Leave call" onPress={onLeave} style={styles.closeButton}>
            <MaterialCommunityIcons name="close" size={22} color={colors.cream} />
          </Pressable>
        </View>

        <ScrollView
          style={styles.contentScroll}
          contentContainerStyle={[styles.content, desktop && styles.contentDesktop]}
          showsVerticalScrollIndicator={false}
        >
          <View style={styles.main}>
            <View style={styles.callMeta}>
              <Text style={styles.category}>{call.category.toUpperCase()}</Text>
              {call.sponsored && (
                <View style={styles.sponsoredLabel}>
                  <MaterialCommunityIcons name="bullhorn-outline" size={13} color={colors.amber} />
                  <Text style={styles.sponsoredLabelText}>SPONSORED</Text>
                </View>
              )}
            </View>
            <Text style={styles.title}>{call.title}</Text>
            <View style={styles.listeningRow}>
              <MaterialCommunityIcons name="account-multiple" size={17} color={colors.muted} />
              <Text style={styles.listeningText}>{call.participants + (role === 'listener' ? 1 : 0)} listening</Text>
              <Text style={styles.dot}>•</Text>
              <Text style={styles.listeningText}>{call.minutesRemaining} minutes left</Text>
            </View>

            <View style={styles.stage}>
              <View style={[styles.activeSpeaker, { borderColor: call.accent }]}>
                <View style={styles.speakingRingOuter}>
                  <View style={styles.speakingRingInner}>
                    <Text style={styles.activeInitials}>{call.hostInitials}</Text>
                  </View>
                </View>
                <View style={styles.activeSpeakerCopy}>
                  <View style={styles.activeNameRow}>
                    <Text style={styles.activeName}>{call.host}</Text>
                    <MaterialCommunityIcons name="check-decagram" size={16} color={colors.sky} />
                  </View>
                  <Text style={styles.activeRole}>Host · Speaking now</Text>
                  <Waveform color={call.accent} compact />
                </View>
              </View>

              <View style={styles.otherSpeakers}>
                {call.speakers.slice(1).map((initials, index) => (
                  <View key={`${initials}-${index}`} style={styles.person}>
                    <View
                      style={[
                        styles.personAvatar,
                        { borderColor: participantPalette[(index + 1) % participantPalette.length] },
                      ]}
                    >
                      <Text style={styles.personInitials}>{initials}</Text>
                    </View>
                    <MaterialCommunityIcons name="microphone" size={13} color={colors.muted} />
                  </View>
                ))}
                <View style={styles.person}>
                  <View style={[styles.personAvatar, styles.moreAvatar]}>
                    <Text style={styles.moreText}>+{Math.max(1, call.participants - call.speakers.length)}</Text>
                  </View>
                  <Text style={styles.audienceLabel}>Audience</Text>
                </View>
              </View>
            </View>
          </View>

          <View style={styles.sidebar}>
            <View style={styles.sponsorCard}>
              <View style={styles.sponsorTop}>
                <View>
                  <Text style={styles.sponsorEyebrow}>NEXT 7-SECOND SPONSOR</Text>
                  <Text style={styles.sponsorTimer}>{formatTimer(nextSponsor)}</Text>
                </View>
                <View style={styles.sevenBadge}>
                  <Text style={styles.sevenBadgeText}>7/7</Text>
                </View>
              </View>
              <Text style={styles.sponsorName}>{call.sponsor ?? 'Sponsor placement available'}</Text>
              <Text style={styles.sponsorBody}>The host places each message at a natural pause in the conversation.</Text>
              <Pressable
                onPress={() => setSponsorSeconds(7)}
                disabled={sponsorSeconds > 0}
                style={[styles.sponsorPreview, sponsorSeconds > 0 && styles.sponsorPreviewActive]}
              >
                <MaterialCommunityIcons
                  name={sponsorSeconds > 0 ? 'volume-high' : 'play-circle-outline'}
                  size={19}
                  color={colors.amber}
                />
                <Text style={styles.sponsorPreviewText}>
                  {sponsorSeconds > 0 ? `Sponsor playing · ${sponsorSeconds}s` : role === 'host' ? 'Run sponsor preview' : 'Preview 7/7 moment'}
                </Text>
              </Pressable>
            </View>

            <View style={styles.callStandards}>
              <MaterialCommunityIcons name="shield-check-outline" size={20} color={colors.mint} />
              <View style={styles.standardsCopy}>
                <Text style={styles.standardsTitle}>Respect the conversation</Text>
                <Text style={styles.standardsText}>Be thoughtful. No harassment, hate or deceptive promotion.</Text>
              </View>
            </View>
          </View>
        </ScrollView>

        <View style={styles.controlsWrap}>
          <View style={styles.controls}>
            <Pressable onPress={() => setMuted((value) => !value)} style={styles.control}>
              <View style={[styles.controlIcon, !muted && role === 'host' && styles.controlIconActive]}>
                <MaterialCommunityIcons
                  name={muted ? 'microphone-off' : 'microphone'}
                  size={21}
                  color={!muted && role === 'host' ? colors.ink : colors.cream}
                />
              </View>
              <Text style={styles.controlLabel}>{muted ? 'Muted' : 'Mute'}</Text>
            </Pressable>

            {role === 'listener' && (
              <Pressable onPress={toggleHand} style={styles.control}>
                <View style={[styles.controlIcon, handRaised && styles.controlIconActive]}>
                  <MaterialCommunityIcons
                    name="hand-back-right-outline"
                    size={21}
                    color={handRaised ? colors.ink : colors.cream}
                  />
                </View>
                <Text style={styles.controlLabel}>{handRaised ? 'Raised' : 'Raise hand'}</Text>
              </Pressable>
            )}

            <Pressable onPress={() => onNotify('Call link copied and ready to share.')} style={styles.control}>
              <View style={styles.controlIcon}>
                <MaterialCommunityIcons name="share-variant-outline" size={21} color={colors.cream} />
              </View>
              <Text style={styles.controlLabel}>Share</Text>
            </Pressable>

            <Pressable onPress={() => onNotify('This call has been reported for review.')} style={styles.control}>
              <View style={styles.controlIcon}>
                <MaterialCommunityIcons name="flag-outline" size={21} color={colors.cream} />
              </View>
              <Text style={styles.controlLabel}>Report</Text>
            </Pressable>

            <Pressable onPress={onLeave} style={styles.control}>
              <View style={[styles.controlIcon, styles.leaveIcon]}>
                <MaterialCommunityIcons name="phone-hangup" size={22} color={colors.white} />
              </View>
              <Text style={styles.controlLabel}>{role === 'host' ? 'End call' : 'Leave'}</Text>
            </Pressable>
          </View>
        </View>
      </SafeAreaView>

      {sponsorSeconds > 0 && (
        <View style={styles.sponsorOverlay}>
          <View style={styles.overlayCard}>
            <View style={styles.overlayTop}>
              <Text style={styles.overlayEyebrow}>7/7 SPONSOR MESSAGE</Text>
              <Text style={styles.overlaySeconds}>{sponsorSeconds}</Text>
            </View>
            <View style={styles.overlayLogo}>
              <MaterialCommunityIcons name="chart-timeline-variant-shimmer" size={32} color={colors.ink} />
            </View>
            <Text style={styles.overlaySponsor}>{call.sponsor ?? 'Northstar CRM'}</Text>
            <Text style={styles.overlayScript}>Spend less time typing and more time selling.</Text>
            <Waveform color={colors.amber} />
            <Text style={styles.overlayPromise}>Conversation resumes automatically</Text>
          </View>
        </View>
      )}
    </View>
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
  glow: {
    position: 'absolute',
    top: -180,
    alignSelf: 'center',
    width: 580,
    height: 580,
    borderRadius: 300,
    backgroundColor: 'rgba(112,200,255,0.05)',
  },
  topBar: {
    width: '100%',
    maxWidth: 1240,
    alignSelf: 'center',
    minHeight: 68,
    paddingHorizontal: 20,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
  },
  liveBadge: {
    height: 30,
    paddingHorizontal: 11,
    borderRadius: radii.pill,
    backgroundColor: 'rgba(255,114,94,0.13)',
    flexDirection: 'row',
    alignItems: 'center',
    gap: 6,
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
    fontSize: 8,
    letterSpacing: 1.2,
  },
  liveTime: {
    marginLeft: 4,
    color: colors.creamMuted,
    fontFamily: font.medium,
    fontSize: 10,
  },
  closeButton: {
    width: 40,
    height: 40,
    borderRadius: 14,
    borderWidth: 1,
    borderColor: colors.border,
    backgroundColor: colors.panel,
    alignItems: 'center',
    justifyContent: 'center',
  },
  content: {
    width: '100%',
    maxWidth: 1180,
    alignSelf: 'center',
    paddingHorizontal: 20,
    paddingVertical: 14,
    gap: 18,
  },
  contentScroll: {
    flex: 1,
  },
  contentDesktop: {
    flexGrow: 1,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 35,
  },
  main: {
    flex: 1.4,
  },
  callMeta: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 13,
  },
  category: {
    color: colors.amber,
    fontFamily: font.bold,
    fontSize: 8,
    letterSpacing: 1.4,
  },
  sponsoredLabel: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 5,
  },
  sponsoredLabelText: {
    color: colors.amber,
    fontFamily: font.bold,
    fontSize: 7,
    letterSpacing: 1,
  },
  title: {
    marginTop: 11,
    maxWidth: 730,
    color: colors.cream,
    fontFamily: font.display,
    fontSize: 36,
    lineHeight: 42,
    letterSpacing: -1.5,
  },
  listeningRow: {
    marginTop: 10,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 6,
  },
  listeningText: {
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 10,
  },
  dot: {
    color: colors.muted,
    fontSize: 9,
  },
  stage: {
    marginTop: 26,
    padding: 20,
    borderRadius: radii.xl,
    borderWidth: 1,
    borderColor: colors.border,
    backgroundColor: 'rgba(18,37,58,0.68)',
  },
  activeSpeaker: {
    minHeight: 118,
    padding: 18,
    borderRadius: radii.lg,
    borderWidth: 1,
    backgroundColor: colors.panelLight,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 17,
  },
  speakingRingOuter: {
    width: 78,
    height: 78,
    borderRadius: 28,
    borderWidth: 1,
    borderColor: 'rgba(255,181,71,0.22)',
    alignItems: 'center',
    justifyContent: 'center',
  },
  speakingRingInner: {
    width: 62,
    height: 62,
    borderRadius: 22,
    backgroundColor: colors.cream,
    alignItems: 'center',
    justifyContent: 'center',
  },
  activeInitials: {
    color: colors.ink,
    fontFamily: font.bold,
    fontSize: 17,
  },
  activeSpeakerCopy: {
    flex: 1,
  },
  activeNameRow: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 5,
  },
  activeName: {
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 17,
  },
  activeRole: {
    marginTop: 3,
    marginBottom: 4,
    color: colors.mint,
    fontFamily: font.medium,
    fontSize: 9,
  },
  otherSpeakers: {
    marginTop: 18,
    flexDirection: 'row',
    alignItems: 'flex-start',
    flexWrap: 'wrap',
    gap: 18,
  },
  person: {
    alignItems: 'center',
    gap: 5,
  },
  personAvatar: {
    width: 48,
    height: 48,
    borderRadius: 17,
    borderWidth: 1.5,
    backgroundColor: colors.navy,
    alignItems: 'center',
    justifyContent: 'center',
  },
  personInitials: {
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 11,
  },
  moreAvatar: {
    borderColor: colors.borderStrong,
    backgroundColor: 'rgba(255,255,255,0.06)',
  },
  moreText: {
    color: colors.creamMuted,
    fontFamily: font.bold,
    fontSize: 10,
  },
  audienceLabel: {
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 7,
  },
  sidebar: {
    flex: 0.7,
    gap: 13,
  },
  sponsorCard: {
    padding: 20,
    borderRadius: radii.xl,
    borderWidth: 1,
    borderColor: 'rgba(255,181,71,0.20)',
    backgroundColor: 'rgba(255,181,71,0.06)',
  },
  sponsorTop: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'flex-start',
  },
  sponsorEyebrow: {
    color: colors.muted,
    fontFamily: font.bold,
    fontSize: 7,
    letterSpacing: 1.1,
  },
  sponsorTimer: {
    marginTop: 4,
    color: colors.cream,
    fontFamily: font.display,
    fontSize: 30,
  },
  sevenBadge: {
    width: 45,
    height: 45,
    borderRadius: 15,
    backgroundColor: colors.amber,
    alignItems: 'center',
    justifyContent: 'center',
  },
  sevenBadgeText: {
    color: colors.ink,
    fontFamily: font.display,
    fontSize: 14,
  },
  sponsorName: {
    marginTop: 17,
    color: colors.amber,
    fontFamily: font.bold,
    fontSize: 15,
  },
  sponsorBody: {
    marginTop: 5,
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 9,
    lineHeight: 14,
  },
  sponsorPreview: {
    minHeight: 44,
    marginTop: 15,
    paddingHorizontal: 13,
    borderRadius: 12,
    borderWidth: 1,
    borderColor: 'rgba(255,181,71,0.22)',
    flexDirection: 'row',
    alignItems: 'center',
    gap: 7,
  },
  sponsorPreviewActive: {
    backgroundColor: 'rgba(255,181,71,0.08)',
  },
  sponsorPreviewText: {
    color: colors.amber,
    fontFamily: font.medium,
    fontSize: 10,
  },
  callStandards: {
    padding: 15,
    borderRadius: radii.lg,
    backgroundColor: colors.panel,
    borderWidth: 1,
    borderColor: colors.border,
    flexDirection: 'row',
    alignItems: 'flex-start',
    gap: 10,
  },
  standardsCopy: {
    flex: 1,
  },
  standardsTitle: {
    color: colors.cream,
    fontFamily: font.medium,
    fontSize: 10,
  },
  standardsText: {
    marginTop: 3,
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 8,
    lineHeight: 12,
  },
  controlsWrap: {
    paddingHorizontal: 16,
    paddingBottom: 12,
  },
  controls: {
    alignSelf: 'center',
    minHeight: 82,
    paddingVertical: 10,
    paddingHorizontal: 18,
    borderRadius: 26,
    backgroundColor: colors.panel,
    borderWidth: 1,
    borderColor: colors.borderStrong,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 18,
  },
  control: {
    minWidth: 50,
    alignItems: 'center',
    gap: 5,
  },
  controlIcon: {
    width: 43,
    height: 43,
    borderRadius: 15,
    backgroundColor: colors.navySoft,
    alignItems: 'center',
    justifyContent: 'center',
  },
  controlIconActive: {
    backgroundColor: colors.amber,
  },
  leaveIcon: {
    backgroundColor: colors.coral,
  },
  controlLabel: {
    color: colors.muted,
    fontFamily: font.medium,
    fontSize: 7,
  },
  sponsorOverlay: {
    position: 'absolute',
    left: 0,
    right: 0,
    top: 0,
    bottom: 0,
    zIndex: 20,
    backgroundColor: 'rgba(3,9,17,0.88)',
    alignItems: 'center',
    justifyContent: 'center',
    padding: 22,
  },
  overlayCard: {
    width: '100%',
    maxWidth: 470,
    padding: 28,
    borderRadius: radii.xl,
    borderWidth: 1,
    borderColor: 'rgba(255,181,71,0.35)',
    backgroundColor: colors.panelLight,
    alignItems: 'center',
  },
  overlayTop: {
    width: '100%',
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
  },
  overlayEyebrow: {
    color: colors.amber,
    fontFamily: font.bold,
    fontSize: 9,
    letterSpacing: 1.3,
  },
  overlaySeconds: {
    color: colors.cream,
    fontFamily: font.display,
    fontSize: 26,
  },
  overlayLogo: {
    marginTop: 22,
    width: 68,
    height: 68,
    borderRadius: 23,
    backgroundColor: colors.amber,
    alignItems: 'center',
    justifyContent: 'center',
  },
  overlaySponsor: {
    marginTop: 14,
    color: colors.cream,
    fontFamily: font.display,
    fontSize: 25,
  },
  overlayScript: {
    marginTop: 7,
    color: colors.creamMuted,
    fontFamily: font.regular,
    textAlign: 'center',
    fontSize: 14,
  },
  overlayPromise: {
    marginTop: 12,
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 8,
  },
});
