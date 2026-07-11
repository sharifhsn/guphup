import { MaterialCommunityIcons } from '@expo/vector-icons';
import { useEffect, useMemo, useState } from 'react';
import { Pressable, StyleSheet, Text, TextInput, useWindowDimensions, View } from 'react-native';
import { AppHeader } from '../components/AppHeader';
import { PrimaryButton } from '../components/PrimaryButton';
import { ScreenShell } from '../components/ScreenShell';
import { Waveform } from '../components/Waveform';
import { liveCalls } from '../data/calls';
import { colors, font, radii } from '../theme';
import { Call } from '../types';

type Props = {
  onBack: () => void;
  onComplete: (message: string) => void;
  onProfile: () => void;
};

const bids = [25, 40, 75, 125];

export function AdvertiseScreen({ onBack, onComplete, onProfile }: Props) {
  const { width } = useWindowDimensions();
  const desktop = width >= 900;
  const [selectedCall, setSelectedCall] = useState<Call>(liveCalls[0]);
  const [script, setScript] = useState('');
  const [bid, setBid] = useState(40);
  const [budget, setBudget] = useState(250);
  const [previewSeconds, setPreviewSeconds] = useState(0);

  const words = script.trim() ? script.trim().split(/\s+/).length : 0;
  const estimatedSlotCost = useMemo(() => (selectedCall.participants * bid) / 1000, [bid, selectedCall]);
  const eligible = words >= 3 && words <= 18;

  useEffect(() => {
    if (previewSeconds <= 0) return;
    const interval = setInterval(() => {
      setPreviewSeconds((seconds) => Math.max(0, seconds - 1));
    }, 1000);
    return () => clearInterval(interval);
  }, [previewSeconds]);

  return (
    <ScreenShell>
      <AppHeader title="Advertise on a Call" onBack={onBack} onProfile={onProfile} />
      <View style={styles.heading}>
        <Text style={styles.eyebrow}>SEVEN SECONDS OF ATTENTION</Text>
        <Text style={styles.title}>Say less. Mean more.</Text>
        <Text style={styles.subtitle}>
          Select a relevant live call, create a seven-second message and bid only for connected listeners.
        </Text>
      </View>

      <View style={[styles.layout, desktop && styles.layoutDesktop]}>
        <View style={styles.formCard}>
          <Text style={styles.stepLabel}>01 · CHOOSE A CALL</Text>
          <View style={styles.callOptions}>
            {liveCalls.slice(0, 4).map((call) => {
              const active = selectedCall.id === call.id;
              return (
                <Pressable
                  key={call.id}
                  onPress={() => setSelectedCall(call)}
                  style={[styles.callOption, active && styles.callOptionActive]}
                >
                  <View style={[styles.callAccent, { backgroundColor: call.accent }]} />
                  <View style={styles.callCopy}>
                    <Text numberOfLines={2} style={styles.callTitle}>
                      {call.title}
                    </Text>
                    <View style={styles.callMeta}>
                      <MaterialCommunityIcons name="account-multiple" size={13} color={colors.muted} />
                      <Text style={styles.callMetaText}>{call.participants} connected</Text>
                      <Text style={styles.callMetaDot}>•</Text>
                      <Text style={styles.callMetaText}>{call.category}</Text>
                    </View>
                  </View>
                  <MaterialCommunityIcons
                    name={active ? 'radiobox-marked' : 'radiobox-blank'}
                    size={20}
                    color={active ? colors.amber : colors.muted}
                  />
                </Pressable>
              );
            })}
          </View>

          <View style={styles.divider} />
          <Text style={styles.stepLabel}>02 · WRITE YOUR 7-SECOND MESSAGE</Text>
          <Text style={styles.inputHelp}>Most people speak 14–18 words in seven seconds.</Text>
          <TextInput
            accessibilityLabel="Seven second advertisement script"
            value={script}
            onChangeText={(value) => setScript(value.slice(0, 150))}
            placeholder="Northstar CRM helps sales teams spend less time typing and more time selling."
            placeholderTextColor={colors.muted}
            multiline
            numberOfLines={4}
            style={styles.scriptInput}
          />
          <View style={styles.scriptFooter}>
            <Text style={[styles.wordCount, words > 18 && styles.wordCountOver]}>{words}/18 words</Text>
            <Text style={styles.readTime}>≈ {Math.max(1, Math.ceil(words / 2.4))} seconds</Text>
          </View>

          <Pressable
            disabled={!eligible || previewSeconds > 0}
            onPress={() => setPreviewSeconds(7)}
            style={[styles.previewButton, (!eligible || previewSeconds > 0) && styles.previewButtonDisabled]}
          >
            <MaterialCommunityIcons
              name={previewSeconds > 0 ? 'volume-high' : 'play-circle-outline'}
              size={21}
              color={colors.amber}
            />
            <Text style={styles.previewButtonText}>
              {previewSeconds > 0 ? `Preview playing · ${previewSeconds}s` : 'Preview seven-second placement'}
            </Text>
            {previewSeconds > 0 && <Waveform color={colors.amber} compact />}
          </Pressable>

          <View style={styles.divider} />
          <Text style={styles.stepLabel}>03 · SET YOUR BID</Text>
          <Text style={styles.inputHelp}>Your maximum cost per 1,000 connected listeners.</Text>
          <View style={styles.bidGrid}>
            {bids.map((amount) => {
              const active = bid === amount;
              return (
                <Pressable key={amount} onPress={() => setBid(amount)} style={[styles.bid, active && styles.bidActive]}>
                  <Text style={[styles.bidAmount, active && styles.bidAmountActive]}>${amount}</Text>
                  <Text style={[styles.bidUnit, active && styles.bidUnitActive]}>CPM</Text>
                </Pressable>
              );
            })}
          </View>

          <Text style={styles.budgetLabel}>Campaign budget</Text>
          <View style={styles.budgetRow}>
            {[100, 250, 500, 1000].map((amount) => (
              <Pressable
                key={amount}
                onPress={() => setBudget(amount)}
                style={[styles.budgetChoice, budget === amount && styles.budgetChoiceActive]}
              >
                <Text style={[styles.budgetText, budget === amount && styles.budgetTextActive]}>${amount}</Text>
              </Pressable>
            ))}
          </View>
        </View>

        <View style={styles.sidebar}>
          <View style={styles.placementCard}>
            <View style={styles.placementTop}>
              <View style={styles.adBadge}>
                <MaterialCommunityIcons name="bullhorn-outline" size={15} color={colors.amber} />
                <Text style={styles.adBadgeText}>7/7 SPONSOR</Text>
              </View>
              <Text style={styles.placementDuration}>7 sec</Text>
            </View>
            <Text style={styles.placementLabel}>YOUR MESSAGE ON</Text>
            <Text style={styles.placementTitle}>{selectedCall.title}</Text>
            <View style={styles.placementHost}>
              <View style={[styles.hostAvatar, { borderColor: selectedCall.accent }]}>
                <Text style={styles.hostAvatarText}>{selectedCall.hostInitials}</Text>
              </View>
              <View>
                <Text style={styles.hostName}>{selectedCall.host}</Text>
                <Text style={styles.hostRole}>{selectedCall.hostRole}</Text>
              </View>
            </View>
            <View style={styles.listenerBlock}>
              <MaterialCommunityIcons name="headphones" size={23} color={colors.mint} />
              <View>
                <Text style={styles.listenerCount}>{selectedCall.participants}</Text>
                <Text style={styles.listenerLabel}>CONNECTED LISTENERS NOW</Text>
              </View>
            </View>
          </View>

          <View style={styles.summaryCard}>
            <Text style={styles.summaryTitle}>Bid summary</Text>
            <View style={styles.summaryRow}>
              <Text style={styles.summaryLabel}>Maximum bid</Text>
              <Text style={styles.summaryValue}>${bid} CPM</Text>
            </View>
            <View style={styles.summaryRow}>
              <Text style={styles.summaryLabel}>Estimated placement</Text>
              <Text style={styles.summaryValue}>${estimatedSlotCost.toFixed(2)}</Text>
            </View>
            <View style={styles.summaryRow}>
              <Text style={styles.summaryLabel}>Campaign budget</Text>
              <Text style={styles.summaryValue}>${budget}</Text>
            </View>
            <View style={styles.summaryDivider} />
            <View style={styles.summaryRow}>
              <Text style={styles.summaryTotalLabel}>Estimated placements</Text>
              <Text style={styles.summaryTotalValue}>
                {Math.max(1, Math.floor(budget / Math.max(estimatedSlotCost, 1)))}
              </Text>
            </View>
            <Text style={styles.summaryNote}>Final charges use qualified, connected listener counts at playback.</Text>
          </View>

          <PrimaryButton
            label="Submit campaign for review"
            icon="shield-check-outline"
            disabled={!eligible}
            onPress={() => onComplete('Campaign submitted. We’ll review the seven-second message before it runs.')}
          />
          <Text style={styles.disclaimer}>No payment is collected in this prototype.</Text>
        </View>
      </View>
    </ScreenShell>
  );
}

const styles = StyleSheet.create({
  heading: {
    marginTop: 36,
    maxWidth: 800,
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
    fontSize: 40,
    lineHeight: 46,
    letterSpacing: -1.7,
  },
  subtitle: {
    marginTop: 8,
    maxWidth: 700,
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 14,
    lineHeight: 21,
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
  inputHelp: {
    marginTop: 7,
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 10,
  },
  callOptions: {
    marginTop: 14,
    gap: 8,
  },
  callOption: {
    position: 'relative',
    overflow: 'hidden',
    minHeight: 78,
    padding: 14,
    borderRadius: radii.md,
    borderWidth: 1,
    borderColor: colors.border,
    backgroundColor: colors.navy,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  callOptionActive: {
    borderColor: 'rgba(255,181,71,0.50)',
    backgroundColor: 'rgba(255,181,71,0.06)',
  },
  callAccent: {
    position: 'absolute',
    left: 0,
    top: 13,
    bottom: 13,
    width: 3,
    borderTopRightRadius: 3,
    borderBottomRightRadius: 3,
  },
  callCopy: {
    flex: 1,
  },
  callTitle: {
    color: colors.cream,
    fontFamily: font.medium,
    fontSize: 12,
    lineHeight: 17,
  },
  callMeta: {
    marginTop: 6,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 5,
  },
  callMetaText: {
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 9,
  },
  callMetaDot: {
    color: colors.muted,
    fontSize: 8,
  },
  divider: {
    height: 1,
    marginVertical: 27,
    backgroundColor: colors.border,
  },
  scriptInput: {
    minHeight: 115,
    marginTop: 13,
    padding: 15,
    borderRadius: radii.md,
    borderWidth: 1,
    borderColor: colors.borderStrong,
    backgroundColor: colors.navy,
    color: colors.cream,
    fontFamily: font.regular,
    fontSize: 15,
    lineHeight: 23,
    textAlignVertical: 'top',
    outlineStyle: 'none',
  } as never,
  scriptFooter: {
    marginTop: 6,
    flexDirection: 'row',
    justifyContent: 'space-between',
  },
  wordCount: {
    color: colors.mint,
    fontFamily: font.medium,
    fontSize: 9,
  },
  wordCountOver: {
    color: colors.coral,
  },
  readTime: {
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 9,
  },
  previewButton: {
    minHeight: 49,
    marginTop: 15,
    paddingHorizontal: 15,
    borderRadius: 13,
    borderWidth: 1,
    borderColor: 'rgba(255,181,71,0.30)',
    backgroundColor: 'rgba(255,181,71,0.06)',
    flexDirection: 'row',
    alignItems: 'center',
    gap: 9,
  },
  previewButtonDisabled: {
    opacity: 0.46,
  },
  previewButtonText: {
    flex: 1,
    color: colors.amber,
    fontFamily: font.medium,
    fontSize: 11,
  },
  bidGrid: {
    marginTop: 14,
    flexDirection: 'row',
    flexWrap: 'wrap',
    gap: 8,
  },
  bid: {
    flex: 1,
    minWidth: 75,
    height: 62,
    borderRadius: 14,
    borderWidth: 1,
    borderColor: colors.border,
    alignItems: 'center',
    justifyContent: 'center',
  },
  bidActive: {
    backgroundColor: colors.amber,
    borderColor: colors.amber,
  },
  bidAmount: {
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 18,
  },
  bidAmountActive: {
    color: colors.ink,
  },
  bidUnit: {
    color: colors.muted,
    fontFamily: font.bold,
    fontSize: 7,
    letterSpacing: 0.9,
  },
  bidUnitActive: {
    color: 'rgba(7,17,31,0.62)',
  },
  budgetLabel: {
    marginTop: 21,
    marginBottom: 8,
    color: colors.creamMuted,
    fontFamily: font.medium,
    fontSize: 11,
  },
  budgetRow: {
    flexDirection: 'row',
    flexWrap: 'wrap',
    gap: 7,
  },
  budgetChoice: {
    paddingVertical: 9,
    paddingHorizontal: 15,
    borderRadius: radii.pill,
    borderWidth: 1,
    borderColor: colors.border,
  },
  budgetChoiceActive: {
    borderColor: colors.mint,
    backgroundColor: 'rgba(90,215,181,0.09)',
  },
  budgetText: {
    color: colors.muted,
    fontFamily: font.medium,
    fontSize: 10,
  },
  budgetTextActive: {
    color: colors.mint,
    fontFamily: font.bold,
  },
  sidebar: {
    flex: 0.72,
    gap: 13,
  },
  placementCard: {
    padding: 21,
    borderRadius: radii.xl,
    borderWidth: 1,
    borderColor: colors.borderStrong,
    backgroundColor: colors.panelLight,
  },
  placementTop: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
  },
  adBadge: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 6,
  },
  adBadgeText: {
    color: colors.amber,
    fontFamily: font.bold,
    fontSize: 8,
    letterSpacing: 1.2,
  },
  placementDuration: {
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 11,
  },
  placementLabel: {
    marginTop: 24,
    color: colors.muted,
    fontFamily: font.bold,
    fontSize: 7,
    letterSpacing: 1.2,
  },
  placementTitle: {
    marginTop: 6,
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 20,
    lineHeight: 26,
    letterSpacing: -0.5,
  },
  placementHost: {
    marginTop: 20,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 11,
  },
  hostAvatar: {
    width: 42,
    height: 42,
    borderRadius: 14,
    borderWidth: 1.5,
    alignItems: 'center',
    justifyContent: 'center',
    backgroundColor: colors.navy,
  },
  hostAvatarText: {
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 11,
  },
  hostName: {
    color: colors.cream,
    fontFamily: font.medium,
    fontSize: 11,
  },
  hostRole: {
    marginTop: 2,
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 8,
  },
  listenerBlock: {
    marginTop: 21,
    padding: 15,
    borderRadius: radii.md,
    backgroundColor: 'rgba(7,17,31,0.48)',
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  listenerCount: {
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 18,
  },
  listenerLabel: {
    color: colors.muted,
    fontFamily: font.bold,
    fontSize: 7,
    letterSpacing: 0.8,
  },
  summaryCard: {
    padding: 19,
    borderRadius: radii.lg,
    borderWidth: 1,
    borderColor: colors.border,
    backgroundColor: colors.panel,
  },
  summaryTitle: {
    marginBottom: 10,
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 14,
  },
  summaryRow: {
    minHeight: 30,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: 15,
  },
  summaryLabel: {
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 10,
  },
  summaryValue: {
    color: colors.creamMuted,
    fontFamily: font.medium,
    fontSize: 10,
  },
  summaryDivider: {
    height: 1,
    marginVertical: 8,
    backgroundColor: colors.border,
  },
  summaryTotalLabel: {
    color: colors.cream,
    fontFamily: font.medium,
    fontSize: 11,
  },
  summaryTotalValue: {
    color: colors.mint,
    fontFamily: font.bold,
    fontSize: 18,
  },
  summaryNote: {
    marginTop: 8,
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 8,
    lineHeight: 13,
  },
  disclaimer: {
    color: colors.muted,
    fontFamily: font.regular,
    textAlign: 'center',
    fontSize: 9,
  },
});
