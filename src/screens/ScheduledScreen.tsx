import { MaterialCommunityIcons } from '@expo/vector-icons';
import { StyleSheet, Text, View } from 'react-native';
import { AppHeader } from '../components/AppHeader';
import { PrimaryButton } from '../components/PrimaryButton';
import { ScreenShell } from '../components/ScreenShell';
import { addCallToCalendar } from '../services/calendar';
import { colors, font, radii } from '../theme';
import { Call } from '../types';

type Props = {
  call: Call;
  onHome: () => void;
  onNotify: (message: string) => void;
  onProfile: () => void;
};

export function ScheduledScreen({ call, onHome, onNotify, onProfile }: Props) {
  const startDate = call.scheduledAt ? new Date(call.scheduledAt) : new Date(Date.now() + 30 * 60_000);

  const saveCalendar = async () => {
    const result = await addCallToCalendar({
      title: `${call.title} — ${call.host}`,
      description: `${call.description}\nHosted on GupHup Live.`,
      startDate,
      endDate: new Date(startDate.getTime() + call.durationMinutes * 60_000),
      url: `https://guphup.live/calls/${call.id}`,
    });
    onNotify(result.message);
  };

  return (
    <ScreenShell>
      <AppHeader onProfile={onProfile} />
      <View style={styles.wrap}>
        <View style={styles.successIcon}>
          <MaterialCommunityIcons name="calendar-check" size={35} color={colors.ink} />
        </View>
        <Text style={styles.eyebrow}>YOUR CALL IS SCHEDULED</Text>
        <Text style={styles.title}>{call.title}</Text>
        <Text style={styles.date}>
          {startDate.toLocaleDateString('en-US', { weekday: 'long', month: 'long', day: 'numeric' })} ·{' '}
          {startDate.toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit' })}
        </Text>

        <View style={styles.summary}>
          <View style={styles.summaryItem}>
            <MaterialCommunityIcons name="clock-outline" size={20} color={colors.amber} />
            <Text style={styles.summaryValue}>{call.durationMinutes} minutes</Text>
            <Text style={styles.summaryLabel}>DURATION</Text>
          </View>
          <View style={styles.summaryDivider} />
          <View style={styles.summaryItem}>
            <MaterialCommunityIcons name="tag-outline" size={20} color={colors.amber} />
            <Text style={styles.summaryValue}>{call.category}</Text>
            <Text style={styles.summaryLabel}>CATEGORY</Text>
          </View>
          <View style={styles.summaryDivider} />
          <View style={styles.summaryItem}>
            <MaterialCommunityIcons name="bullhorn-outline" size={20} color={colors.amber} />
            <Text style={styles.summaryValue}>{call.sponsored ? 'Enabled' : 'Off'}</Text>
            <Text style={styles.summaryLabel}>7/7 SPONSORSHIP</Text>
          </View>
        </View>

        <View style={styles.actions}>
          <PrimaryButton label="Add to my calendar" icon="calendar-plus" onPress={saveCalendar} />
          <PrimaryButton label="Return home" icon="home-outline" variant="outline" onPress={onHome} />
        </View>
        <Text style={styles.note}>We’ll notify followers when your call is about to begin.</Text>
      </View>
    </ScreenShell>
  );
}

const styles = StyleSheet.create({
  wrap: {
    flex: 1,
    minHeight: 580,
    maxWidth: 720,
    width: '100%',
    alignSelf: 'center',
    alignItems: 'center',
    justifyContent: 'center',
    paddingVertical: 50,
  },
  successIcon: {
    width: 76,
    height: 76,
    borderRadius: 26,
    backgroundColor: colors.amber,
    alignItems: 'center',
    justifyContent: 'center',
  },
  eyebrow: {
    marginTop: 23,
    color: colors.mint,
    fontFamily: font.bold,
    fontSize: 9,
    letterSpacing: 1.7,
  },
  title: {
    marginTop: 10,
    color: colors.cream,
    fontFamily: font.display,
    textAlign: 'center',
    fontSize: 35,
    lineHeight: 41,
    letterSpacing: -1.4,
  },
  date: {
    marginTop: 10,
    color: colors.amber,
    fontFamily: font.medium,
    textAlign: 'center',
    fontSize: 13,
  },
  summary: {
    width: '100%',
    marginTop: 32,
    padding: 19,
    borderRadius: radii.lg,
    borderWidth: 1,
    borderColor: colors.border,
    backgroundColor: colors.panel,
    flexDirection: 'row',
    alignItems: 'center',
  },
  summaryItem: {
    flex: 1,
    alignItems: 'center',
    gap: 3,
  },
  summaryValue: {
    marginTop: 4,
    color: colors.cream,
    fontFamily: font.bold,
    textAlign: 'center',
    fontSize: 12,
  },
  summaryLabel: {
    color: colors.muted,
    fontFamily: font.bold,
    textAlign: 'center',
    fontSize: 7,
    letterSpacing: 0.8,
  },
  summaryDivider: {
    width: 1,
    height: 48,
    backgroundColor: colors.border,
  },
  actions: {
    width: '100%',
    maxWidth: 460,
    marginTop: 24,
    gap: 10,
  },
  note: {
    marginTop: 16,
    color: colors.muted,
    fontFamily: font.regular,
    textAlign: 'center',
    fontSize: 10,
  },
});
