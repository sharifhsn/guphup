import { MaterialCommunityIcons } from '@expo/vector-icons';
import { useMemo, useState } from 'react';
import { Pressable, StyleSheet, Switch, Text, TextInput, useWindowDimensions, View } from 'react-native';
import { AppHeader } from '../components/AppHeader';
import { PrimaryButton } from '../components/PrimaryButton';
import { ScreenShell } from '../components/ScreenShell';
import { categories } from '../data/calls';
import { colors, font, radii } from '../theme';
import { Call, CallCategory } from '../types';

type Props = {
  onBack: () => void;
  onCreate: (call: Call, startNow: boolean) => void;
  onProfile: () => void;
};

const durations = [15, 30, 45, 60, 75, 90, 105, 120];
const scheduleOptions = ['In 30 minutes', 'Tomorrow · 12:00 PM', 'Tomorrow · 7:00 PM'];

export function StartCallScreen({ onBack, onCreate, onProfile }: Props) {
  const { width } = useWindowDimensions();
  const desktop = width >= 900;
  const [title, setTitle] = useState('');
  const [description, setDescription] = useState('');
  const [category, setCategory] = useState<CallCategory>('Business');
  const [duration, setDuration] = useState(60);
  const [startNow, setStartNow] = useState(true);
  const [schedule, setSchedule] = useState(scheduleOptions[0]);
  const [sponsorships, setSponsorships] = useState(true);
  const [raiseHand, setRaiseHand] = useState(true);

  const estimatedHostRevenue = useMemo(() => {
    const adSlots = Math.floor(duration / 7);
    const expectedListeners = 50;
    const assumedPricePerListener = 0.04;
    return adSlots * expectedListeners * assumedPricePerListener * 0.5;
  }, [duration]);

  const createCall = () => {
    const scheduledAt = startNow
      ? undefined
      : new Date(Date.now() + (schedule === 'In 30 minutes' ? 30 * 60_000 : schedule.includes('12:00') ? 16 * 3_600_000 : 23 * 3_600_000)).toISOString();

    const call: Call = {
      id: `call-${Date.now()}`,
      title: title.trim(),
      description: description.trim() || 'A live conversation hosted on GupHup.',
      host: 'Shams Haason',
      hostInitials: 'SH',
      hostRole: 'Call host',
      verified: true,
      category,
      language: 'English',
      participants: startNow ? 1 : 0,
      durationMinutes: duration,
      minutesRemaining: duration,
      status: startNow ? 'live' : 'scheduled',
      scheduledAt,
      sponsored: sponsorships,
      sponsor: sponsorships ? 'Open for bids' : undefined,
      accent: colors.amber,
      speakers: ['SH'],
    };

    onCreate(call, startNow);
  };

  return (
    <ScreenShell>
      <AppHeader title="Start a Call" onBack={onBack} onProfile={onProfile} />
      <View style={styles.heading}>
        <Text style={styles.eyebrow}>HOST A LIVE CONVERSATION</Text>
        <Text style={styles.title}>What should the world talk about?</Text>
        <Text style={styles.subtitle}>You control the topic, speakers, duration and sponsorship.</Text>
      </View>

      <View style={[styles.layout, desktop && styles.layoutDesktop]}>
        <View style={styles.formCard}>
          <Text style={styles.stepLabel}>01 · CALL DETAILS</Text>
          <Text style={styles.inputLabel}>Call title</Text>
          <TextInput
            accessibilityLabel="Call title"
            value={title}
            onChangeText={(value) => setTitle(value.slice(0, 90))}
            placeholder="Ask a clear, compelling question"
            placeholderTextColor={colors.muted}
            style={styles.titleInput}
          />
          <Text style={styles.characterCount}>{title.length}/90</Text>

          <Text style={styles.inputLabel}>What will you discuss?</Text>
          <TextInput
            accessibilityLabel="Call description"
            value={description}
            onChangeText={(value) => setDescription(value.slice(0, 240))}
            placeholder="Help people understand why they should join."
            placeholderTextColor={colors.muted}
            multiline
            numberOfLines={4}
            style={[styles.titleInput, styles.descriptionInput]}
          />

          <Text style={styles.inputLabel}>Category</Text>
          <View style={styles.chips}>
            {categories.slice(1).map((item) => {
              const active = category === item;
              return (
                <Pressable
                  key={item}
                  onPress={() => setCategory(item as CallCategory)}
                  style={[styles.chip, active && styles.chipActive]}
                >
                  <Text style={[styles.chipText, active && styles.chipTextActive]}>{item}</Text>
                </Pressable>
              );
            })}
          </View>

          <View style={styles.divider} />
          <Text style={styles.stepLabel}>02 · WHEN & HOW LONG</Text>
          <View style={styles.segmented}>
            <Pressable onPress={() => setStartNow(true)} style={[styles.segment, startNow && styles.segmentActive]}>
              <MaterialCommunityIcons name="access-point" size={17} color={startNow ? colors.ink : colors.muted} />
              <Text style={[styles.segmentText, startNow && styles.segmentTextActive]}>Start now</Text>
            </Pressable>
            <Pressable onPress={() => setStartNow(false)} style={[styles.segment, !startNow && styles.segmentActive]}>
              <MaterialCommunityIcons name="calendar-clock" size={17} color={!startNow ? colors.ink : colors.muted} />
              <Text style={[styles.segmentText, !startNow && styles.segmentTextActive]}>Schedule</Text>
            </Pressable>
          </View>

          {!startNow && (
            <View style={styles.scheduleOptions}>
              {scheduleOptions.map((item) => (
                <Pressable
                  key={item}
                  onPress={() => setSchedule(item)}
                  style={[styles.scheduleOption, schedule === item && styles.scheduleOptionActive]}
                >
                  <MaterialCommunityIcons
                    name={schedule === item ? 'radiobox-marked' : 'radiobox-blank'}
                    size={18}
                    color={schedule === item ? colors.amber : colors.muted}
                  />
                  <Text style={styles.scheduleText}>{item}</Text>
                </Pressable>
              ))}
            </View>
          )}

          <Text style={styles.inputLabel}>Duration</Text>
          <View style={styles.durationGrid}>
            {durations.map((minutes) => {
              const active = duration === minutes;
              return (
                <Pressable
                  key={minutes}
                  onPress={() => setDuration(minutes)}
                  style={[styles.duration, active && styles.durationActive]}
                >
                  <Text style={[styles.durationNumber, active && styles.durationNumberActive]}>{minutes}</Text>
                  <Text style={[styles.durationUnit, active && styles.durationUnitActive]}>MIN</Text>
                </Pressable>
              );
            })}
          </View>

          <View style={styles.divider} />
          <Text style={styles.stepLabel}>03 · CALL SETTINGS</Text>
          <View style={styles.settingRow}>
            <View style={styles.settingIcon}>
              <MaterialCommunityIcons name="hand-back-right-outline" size={20} color={colors.sky} />
            </View>
            <View style={styles.settingCopy}>
              <Text style={styles.settingTitle}>Allow listeners to raise hands</Text>
              <Text style={styles.settingDescription}>You decide who is invited to speak.</Text>
            </View>
            <Switch
              value={raiseHand}
              onValueChange={setRaiseHand}
              trackColor={{ false: colors.panelLight, true: colors.amber }}
              thumbColor={colors.cream}
            />
          </View>
          <View style={styles.settingRow}>
            <View style={styles.settingIcon}>
              <MaterialCommunityIcons name="cash-multiple" size={20} color={colors.mint} />
            </View>
            <View style={styles.settingCopy}>
              <Text style={styles.settingTitle}>Accept 7/7 sponsorships</Text>
              <Text style={styles.settingDescription}>You receive 50% of net sponsorship revenue.</Text>
            </View>
            <Switch
              value={sponsorships}
              onValueChange={setSponsorships}
              trackColor={{ false: colors.panelLight, true: colors.amber }}
              thumbColor={colors.cream}
            />
          </View>
        </View>

        <View style={styles.sidebar}>
          <View style={styles.previewCard}>
            <Text style={styles.previewLabel}>CALL PREVIEW</Text>
            <View style={styles.previewLive}>
              <View style={styles.previewLiveDot} />
              <Text style={styles.previewLiveText}>{startNow ? 'READY TO GO LIVE' : 'UPCOMING'}</Text>
            </View>
            <Text style={[styles.previewTitle, !title && styles.previewPlaceholder]}>
              {title || 'Your call title will appear here'}
            </Text>
            <View style={styles.previewHost}>
              <View style={styles.previewAvatar}>
                <Text style={styles.previewAvatarText}>SH</Text>
              </View>
              <View>
                <Text style={styles.previewHostName}>Shams Haason</Text>
                <Text style={styles.previewHostMeta}>Verified host · {category}</Text>
              </View>
            </View>
            <View style={styles.previewStats}>
              <View style={styles.previewStat}>
                <MaterialCommunityIcons name="clock-outline" size={17} color={colors.amber} />
                <Text style={styles.previewStatText}>{duration} minutes</Text>
              </View>
              <View style={styles.previewStat}>
                <MaterialCommunityIcons name="translate" size={17} color={colors.amber} />
                <Text style={styles.previewStatText}>English</Text>
              </View>
            </View>
          </View>

          {sponsorships && (
            <View style={styles.revenueCard}>
              <View style={styles.revenueTop}>
                <MaterialCommunityIcons name="chart-line" size={20} color={colors.mint} />
                <Text style={styles.revenueLabel}>ILLUSTRATIVE HOST SHARE</Text>
              </View>
              <Text style={styles.revenueAmount}>${estimatedHostRevenue.toFixed(2)}</Text>
              <Text style={styles.revenueText}>
                Based on 50 listeners, {Math.floor(duration / 7)} sponsor moments and an illustrative $40 CPM bid.
              </Text>
              <View style={styles.revenueRule}>
                <Text style={styles.revenueRuleText}>Your share</Text>
                <Text style={styles.revenueRuleValue}>50% net</Text>
              </View>
            </View>
          )}

          <PrimaryButton
            label={startNow ? 'Start my call' : 'Schedule my call'}
            icon={startNow ? 'microphone' : 'calendar-check'}
            disabled={!title.trim()}
            onPress={createCall}
          />
          <Text style={styles.disclaimer}>
            By starting a call, you agree to the GupHup community and host standards.
          </Text>
        </View>
      </View>
    </ScreenShell>
  );
}

const styles = StyleSheet.create({
  heading: {
    marginTop: 36,
    maxWidth: 760,
  },
  eyebrow: {
    color: colors.amber,
    fontFamily: font.bold,
    fontSize: 9,
    letterSpacing: 1.7,
  },
  title: {
    marginTop: 7,
    color: colors.cream,
    fontFamily: font.display,
    fontSize: 38,
    lineHeight: 44,
    letterSpacing: -1.6,
  },
  subtitle: {
    marginTop: 8,
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 14,
  },
  layout: {
    marginTop: 30,
    gap: 18,
  },
  layoutDesktop: {
    flexDirection: 'row',
    alignItems: 'flex-start',
    gap: 22,
  },
  formCard: {
    flex: 1.4,
    padding: 24,
    borderRadius: radii.xl,
    backgroundColor: colors.panel,
    borderWidth: 1,
    borderColor: colors.border,
  },
  stepLabel: {
    color: colors.amber,
    fontFamily: font.bold,
    fontSize: 9,
    letterSpacing: 1.4,
  },
  inputLabel: {
    marginTop: 20,
    marginBottom: 7,
    color: colors.creamMuted,
    fontFamily: font.medium,
    fontSize: 12,
  },
  titleInput: {
    minHeight: 55,
    paddingHorizontal: 15,
    borderRadius: radii.md,
    borderWidth: 1,
    borderColor: colors.borderStrong,
    backgroundColor: colors.navy,
    color: colors.cream,
    fontFamily: font.regular,
    fontSize: 14,
    outlineStyle: 'none',
  } as never,
  descriptionInput: {
    minHeight: 102,
    paddingTop: 14,
    textAlignVertical: 'top',
  },
  characterCount: {
    marginTop: 5,
    alignSelf: 'flex-end',
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 9,
  },
  chips: {
    flexDirection: 'row',
    flexWrap: 'wrap',
    gap: 8,
  },
  chip: {
    paddingVertical: 9,
    paddingHorizontal: 13,
    borderRadius: radii.pill,
    borderWidth: 1,
    borderColor: colors.border,
  },
  chipActive: {
    borderColor: colors.amber,
    backgroundColor: colors.amber,
  },
  chipText: {
    color: colors.muted,
    fontFamily: font.medium,
    fontSize: 10,
  },
  chipTextActive: {
    color: colors.ink,
    fontFamily: font.bold,
  },
  divider: {
    height: 1,
    marginVertical: 27,
    backgroundColor: colors.border,
  },
  segmented: {
    marginTop: 15,
    padding: 4,
    borderRadius: radii.md,
    backgroundColor: colors.navy,
    flexDirection: 'row',
    gap: 4,
  },
  segment: {
    flex: 1,
    minHeight: 45,
    borderRadius: 12,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 7,
  },
  segmentActive: {
    backgroundColor: colors.cream,
  },
  segmentText: {
    color: colors.muted,
    fontFamily: font.medium,
    fontSize: 12,
  },
  segmentTextActive: {
    color: colors.ink,
    fontFamily: font.bold,
  },
  scheduleOptions: {
    marginTop: 10,
    gap: 7,
  },
  scheduleOption: {
    minHeight: 44,
    paddingHorizontal: 13,
    borderRadius: 12,
    borderWidth: 1,
    borderColor: colors.border,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 9,
  },
  scheduleOptionActive: {
    borderColor: 'rgba(255,181,71,0.48)',
    backgroundColor: 'rgba(255,181,71,0.06)',
  },
  scheduleText: {
    color: colors.creamMuted,
    fontFamily: font.medium,
    fontSize: 11,
  },
  durationGrid: {
    flexDirection: 'row',
    flexWrap: 'wrap',
    gap: 8,
  },
  duration: {
    width: 66,
    height: 55,
    borderRadius: 13,
    borderWidth: 1,
    borderColor: colors.border,
    alignItems: 'center',
    justifyContent: 'center',
  },
  durationActive: {
    backgroundColor: colors.amber,
    borderColor: colors.amber,
  },
  durationNumber: {
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 16,
  },
  durationNumberActive: {
    color: colors.ink,
  },
  durationUnit: {
    marginTop: 1,
    color: colors.muted,
    fontFamily: font.bold,
    fontSize: 7,
    letterSpacing: 0.8,
  },
  durationUnitActive: {
    color: 'rgba(7,17,31,0.62)',
  },
  settingRow: {
    minHeight: 70,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  settingIcon: {
    width: 41,
    height: 41,
    borderRadius: 14,
    backgroundColor: colors.navy,
    alignItems: 'center',
    justifyContent: 'center',
  },
  settingCopy: {
    flex: 1,
  },
  settingTitle: {
    color: colors.cream,
    fontFamily: font.medium,
    fontSize: 12,
  },
  settingDescription: {
    marginTop: 3,
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 9,
  },
  sidebar: {
    flex: 0.72,
    gap: 13,
  },
  previewCard: {
    padding: 21,
    borderRadius: radii.xl,
    borderWidth: 1,
    borderColor: colors.border,
    backgroundColor: colors.panelLight,
  },
  previewLabel: {
    color: colors.muted,
    fontFamily: font.bold,
    fontSize: 8,
    letterSpacing: 1.4,
  },
  previewLive: {
    marginTop: 20,
    alignSelf: 'flex-start',
    flexDirection: 'row',
    alignItems: 'center',
    gap: 6,
  },
  previewLiveDot: {
    width: 7,
    height: 7,
    borderRadius: 5,
    backgroundColor: colors.coral,
  },
  previewLiveText: {
    color: colors.coral,
    fontFamily: font.bold,
    fontSize: 8,
    letterSpacing: 1.1,
  },
  previewTitle: {
    marginTop: 13,
    minHeight: 59,
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 21,
    lineHeight: 27,
    letterSpacing: -0.6,
  },
  previewPlaceholder: {
    color: colors.muted,
  },
  previewHost: {
    marginTop: 22,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 11,
  },
  previewAvatar: {
    width: 43,
    height: 43,
    borderRadius: 15,
    backgroundColor: colors.cream,
    alignItems: 'center',
    justifyContent: 'center',
  },
  previewAvatarText: {
    color: colors.ink,
    fontFamily: font.bold,
    fontSize: 12,
  },
  previewHostName: {
    color: colors.cream,
    fontFamily: font.medium,
    fontSize: 12,
  },
  previewHostMeta: {
    marginTop: 2,
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 9,
  },
  previewStats: {
    marginTop: 20,
    paddingTop: 15,
    borderTopWidth: 1,
    borderTopColor: colors.border,
    flexDirection: 'row',
    gap: 16,
  },
  previewStat: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 6,
  },
  previewStatText: {
    color: colors.creamMuted,
    fontFamily: font.medium,
    fontSize: 10,
  },
  revenueCard: {
    padding: 19,
    borderRadius: radii.lg,
    borderWidth: 1,
    borderColor: 'rgba(90,215,181,0.21)',
    backgroundColor: 'rgba(90,215,181,0.06)',
  },
  revenueTop: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 8,
  },
  revenueLabel: {
    color: colors.mint,
    fontFamily: font.bold,
    fontSize: 8,
    letterSpacing: 1.2,
  },
  revenueAmount: {
    marginTop: 13,
    color: colors.cream,
    fontFamily: font.display,
    fontSize: 34,
  },
  revenueText: {
    marginTop: 5,
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 9,
    lineHeight: 14,
  },
  revenueRule: {
    marginTop: 14,
    paddingTop: 12,
    borderTopWidth: 1,
    borderTopColor: 'rgba(90,215,181,0.14)',
    flexDirection: 'row',
    justifyContent: 'space-between',
  },
  revenueRuleText: {
    color: colors.muted,
    fontFamily: font.medium,
    fontSize: 10,
  },
  revenueRuleValue: {
    color: colors.mint,
    fontFamily: font.bold,
    fontSize: 11,
  },
  disclaimer: {
    paddingHorizontal: 10,
    color: colors.muted,
    fontFamily: font.regular,
    textAlign: 'center',
    fontSize: 9,
    lineHeight: 14,
  },
});
