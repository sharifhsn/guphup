import { MaterialCommunityIcons } from '@expo/vector-icons';
import { StyleSheet, Text, View } from 'react-native';
import { colors, font, radii, shadow } from '../theme';

type Props = {
  message?: string;
};

export function Toast({ message }: Props) {
  if (!message) return null;

  return (
    <View pointerEvents="none" style={[styles.toast, shadow]}>
      <MaterialCommunityIcons name="check-circle" size={19} color={colors.mint} />
      <Text style={styles.text}>{message}</Text>
    </View>
  );
}

const styles = StyleSheet.create({
  toast: {
    position: 'absolute',
    zIndex: 100,
    bottom: 28,
    alignSelf: 'center',
    maxWidth: 420,
    marginHorizontal: 20,
    paddingVertical: 13,
    paddingHorizontal: 16,
    borderRadius: radii.md,
    borderWidth: 1,
    borderColor: colors.borderStrong,
    backgroundColor: '#142A3D',
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
  },
  text: {
    flexShrink: 1,
    color: colors.cream,
    fontFamily: font.medium,
    fontSize: 13,
  },
});
