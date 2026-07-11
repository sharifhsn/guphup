import { MaterialCommunityIcons } from '@expo/vector-icons';
import { Pressable, StyleSheet, Text, View } from 'react-native';
import { BrandMark } from './BrandMark';
import { colors, font } from '../theme';

type Props = {
  title?: string;
  onBack?: () => void;
  onProfile?: () => void;
};

export function AppHeader({ title, onBack, onProfile }: Props) {
  return (
    <View style={styles.header}>
      <View style={styles.side}>
        {onBack ? (
          <Pressable accessibilityRole="button" accessibilityLabel="Go back" onPress={onBack} style={styles.iconButton}>
            <MaterialCommunityIcons name="arrow-left" size={22} color={colors.cream} />
          </Pressable>
        ) : (
          <BrandMark />
        )}
      </View>
      {title ? (
        <Text numberOfLines={1} style={styles.title}>
          {title}
        </Text>
      ) : (
        <View />
      )}
      <View style={[styles.side, styles.sideRight]}>
        <Pressable accessibilityRole="button" accessibilityLabel="Open profile" onPress={onProfile} style={styles.avatar}>
          <Text style={styles.avatarText}>SH</Text>
        </Pressable>
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  header: {
    minHeight: 66,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: 12,
  },
  side: {
    minWidth: 84,
  },
  sideRight: {
    alignItems: 'flex-end',
  },
  title: {
    flex: 1,
    color: colors.cream,
    fontFamily: font.bold,
    textAlign: 'center',
    fontSize: 17,
  },
  iconButton: {
    width: 42,
    height: 42,
    borderRadius: 14,
    alignItems: 'center',
    justifyContent: 'center',
    backgroundColor: colors.panel,
    borderWidth: 1,
    borderColor: colors.border,
  },
  avatar: {
    width: 42,
    height: 42,
    borderRadius: 15,
    alignItems: 'center',
    justifyContent: 'center',
    backgroundColor: colors.cream,
  },
  avatarText: {
    color: colors.ink,
    fontFamily: font.bold,
    fontSize: 13,
  },
});
