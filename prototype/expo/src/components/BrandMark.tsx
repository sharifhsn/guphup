import { MaterialCommunityIcons } from '@expo/vector-icons';
import { StyleSheet, Text, View } from 'react-native';
import { colors, font } from '../theme';

type Props = {
  compact?: boolean;
};

export function BrandMark({ compact = false }: Props) {
  return (
    <View style={styles.row}>
      <View style={[styles.iconWrap, compact && styles.iconWrapCompact]}>
        <MaterialCommunityIcons name="message-processing" size={compact ? 18 : 22} color={colors.ink} />
      </View>
      <View>
        <Text style={[styles.name, compact && styles.nameCompact]}>Guphub</Text>
        {!compact && <Text style={styles.live}>LIVE</Text>}
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  row: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
  },
  iconWrap: {
    width: 42,
    height: 42,
    borderRadius: 14,
    alignItems: 'center',
    justifyContent: 'center',
    backgroundColor: colors.amber,
    transform: [{ rotate: '-4deg' }],
  },
  iconWrapCompact: {
    width: 34,
    height: 34,
    borderRadius: 11,
  },
  name: {
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 20,
    letterSpacing: -0.5,
    lineHeight: 22,
  },
  nameCompact: {
    fontSize: 18,
  },
  live: {
    color: colors.amber,
    fontFamily: font.bold,
    fontSize: 9,
    letterSpacing: 3,
    lineHeight: 12,
  },
});
