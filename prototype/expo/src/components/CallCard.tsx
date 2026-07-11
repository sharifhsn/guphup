import { MaterialCommunityIcons } from '@expo/vector-icons';
import { Pressable, StyleSheet, Text, View } from 'react-native';
import { Call } from '../types';
import { colors, font, radii } from '../theme';
import { Waveform } from './Waveform';

type Props = {
  call: Call;
  onPress: (call: Call) => void;
  featured?: boolean;
};

function formatCount(count: number) {
  return new Intl.NumberFormat('en-US').format(count);
}

export function CallCard({ call, onPress, featured = false }: Props) {
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={`Open ${call.title}`}
      onPress={() => onPress(call)}
      style={({ pressed }) => [styles.card, featured && styles.featured, pressed && styles.pressed]}
    >
      <View style={[styles.accent, { backgroundColor: call.accent }]} />
      <View style={styles.topRow}>
        <View style={styles.liveBadge}>
          <View style={styles.liveDot} />
          <Text style={styles.liveText}>LIVE</Text>
        </View>
        <Text style={styles.category}>{call.category}</Text>
        {call.sponsored && (
          <View style={styles.sponsoredBadge}>
            <MaterialCommunityIcons name="bullhorn-outline" size={12} color={colors.amber} />
            <Text style={styles.sponsoredText}>SPONSORED</Text>
          </View>
        )}
      </View>

      <Text style={[styles.title, featured && styles.titleFeatured]} numberOfLines={featured ? 3 : 2}>
        {call.title}
      </Text>

      <View style={styles.hostRow}>
        <View style={[styles.hostAvatar, { borderColor: call.accent }]}>
          <Text style={styles.hostInitials}>{call.hostInitials}</Text>
        </View>
        <View style={styles.hostCopy}>
          <View style={styles.hostNameRow}>
            <Text numberOfLines={1} style={styles.hostName}>
              {call.host}
            </Text>
            {call.verified && <MaterialCommunityIcons name="check-decagram" size={14} color={colors.sky} />}
          </View>
          <Text numberOfLines={1} style={styles.hostRole}>
            {call.hostRole}
          </Text>
        </View>
      </View>

      <View style={styles.footer}>
        <View style={styles.signal}>
          <Waveform color={call.accent} compact />
        </View>
        <View style={styles.stat}>
          <MaterialCommunityIcons name="account-multiple" size={16} color={colors.creamMuted} />
          <Text style={styles.statText}>{formatCount(call.participants)}</Text>
        </View>
        <View style={styles.stat}>
          <MaterialCommunityIcons name="clock-outline" size={15} color={colors.creamMuted} />
          <Text style={styles.statText}>{call.minutesRemaining}m left</Text>
        </View>
        <View style={[styles.joinArrow, { backgroundColor: call.accent }]}>
          <MaterialCommunityIcons name="arrow-top-right" size={18} color={colors.ink} />
        </View>
      </View>
    </Pressable>
  );
}

const styles = StyleSheet.create({
  card: {
    position: 'relative',
    overflow: 'hidden',
    flex: 1,
    minWidth: 270,
    padding: 20,
    borderRadius: radii.lg,
    backgroundColor: colors.panel,
    borderWidth: 1,
    borderColor: colors.border,
  },
  featured: {
    minHeight: 290,
    backgroundColor: colors.panelLight,
  },
  pressed: {
    opacity: 0.84,
    transform: [{ scale: 0.992 }],
  },
  accent: {
    position: 'absolute',
    left: 0,
    top: 26,
    bottom: 26,
    width: 3,
    borderTopRightRadius: 4,
    borderBottomRightRadius: 4,
  },
  topRow: {
    flexDirection: 'row',
    alignItems: 'center',
    flexWrap: 'wrap',
    gap: 8,
  },
  liveBadge: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 5,
    paddingHorizontal: 8,
    height: 24,
    borderRadius: radii.pill,
    backgroundColor: 'rgba(255,114,94,0.14)',
  },
  liveDot: {
    width: 6,
    height: 6,
    borderRadius: 4,
    backgroundColor: colors.coral,
  },
  liveText: {
    color: colors.coral,
    fontFamily: font.bold,
    fontSize: 9,
    letterSpacing: 1.2,
  },
  category: {
    color: colors.muted,
    fontFamily: font.medium,
    fontSize: 11,
  },
  sponsoredBadge: {
    marginLeft: 'auto',
    flexDirection: 'row',
    alignItems: 'center',
    gap: 5,
  },
  sponsoredText: {
    color: colors.amber,
    fontFamily: font.bold,
    fontSize: 8,
    letterSpacing: 1,
  },
  title: {
    marginTop: 15,
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 19,
    lineHeight: 25,
    letterSpacing: -0.45,
  },
  titleFeatured: {
    marginTop: 20,
    fontSize: 25,
    lineHeight: 31,
    letterSpacing: -0.8,
  },
  hostRow: {
    marginTop: 20,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 11,
  },
  hostAvatar: {
    width: 40,
    height: 40,
    borderRadius: 14,
    borderWidth: 1.5,
    alignItems: 'center',
    justifyContent: 'center',
    backgroundColor: colors.navySoft,
  },
  hostInitials: {
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 12,
  },
  hostCopy: {
    flex: 1,
  },
  hostNameRow: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 5,
  },
  hostName: {
    color: colors.cream,
    fontFamily: font.medium,
    fontSize: 13,
  },
  hostRole: {
    marginTop: 2,
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 11,
  },
  footer: {
    marginTop: 'auto',
    paddingTop: 22,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  signal: {
    marginRight: 'auto',
  },
  stat: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 5,
  },
  statText: {
    color: colors.creamMuted,
    fontFamily: font.medium,
    fontSize: 11,
  },
  joinArrow: {
    width: 34,
    height: 34,
    borderRadius: 12,
    alignItems: 'center',
    justifyContent: 'center',
  },
});
