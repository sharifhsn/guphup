import { MaterialCommunityIcons } from '@expo/vector-icons';
import { LinearGradient } from 'expo-linear-gradient';
import { Pressable, StyleProp, StyleSheet, Text, View, ViewStyle } from 'react-native';
import { colors, font, radii } from '../theme';

type Props = {
  label: string;
  onPress: () => void;
  icon?: keyof typeof MaterialCommunityIcons.glyphMap;
  variant?: 'amber' | 'cream' | 'outline' | 'danger';
  disabled?: boolean;
  style?: StyleProp<ViewStyle>;
};

export function PrimaryButton({
  label,
  onPress,
  icon,
  variant = 'amber',
  disabled = false,
  style,
}: Props) {
  const content = (
    <>
      {icon && (
        <MaterialCommunityIcons
          name={icon}
          size={19}
          color={variant === 'outline' ? colors.cream : colors.ink}
        />
      )}
      <Text style={[styles.label, variant === 'outline' && styles.labelOutline]}>{label}</Text>
    </>
  );

  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={label}
      disabled={disabled}
      onPress={onPress}
      style={({ pressed }) => [styles.pressable, style, pressed && styles.pressed, disabled && styles.disabled]}
    >
      {variant === 'amber' ? (
        <LinearGradient
          colors={[colors.amber, colors.amberDeep]}
          start={{ x: 0, y: 0 }}
          end={{ x: 1, y: 1 }}
          style={styles.inner}
        >
          {content}
        </LinearGradient>
      ) : (
        <View
          pointerEvents="none"
          style={[
            styles.inner,
            variant === 'cream' && styles.cream,
            variant === 'outline' && styles.outline,
            variant === 'danger' && styles.danger,
          ]}
        >
          {content}
        </View>
      )}
    </Pressable>
  );
}

const styles = StyleSheet.create({
  pressable: {
    minHeight: 54,
    borderRadius: radii.md,
    overflow: 'hidden',
  },
  inner: {
    flex: 1,
    minHeight: 54,
    paddingHorizontal: 20,
    flexDirection: 'row',
    gap: 9,
    alignItems: 'center',
    justifyContent: 'center',
  },
  cream: {
    backgroundColor: colors.cream,
  },
  outline: {
    backgroundColor: 'transparent',
    borderWidth: 1,
    borderColor: colors.borderStrong,
  },
  danger: {
    backgroundColor: colors.coral,
  },
  label: {
    color: colors.ink,
    fontFamily: font.bold,
    fontSize: 15,
  },
  labelOutline: {
    color: colors.cream,
  },
  pressed: {
    opacity: 0.8,
    transform: [{ scale: 0.99 }],
  },
  disabled: {
    opacity: 0.45,
  },
});
