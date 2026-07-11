import { StyleSheet, View } from 'react-native';

type Props = {
  color: string;
  compact?: boolean;
};

const heights = [7, 14, 9, 21, 13, 27, 17, 10, 24, 15, 8, 19, 12, 25, 9, 16, 7];

export function Waveform({ color, compact = false }: Props) {
  return (
    <View style={[styles.row, compact && styles.rowCompact]}>
      {heights.map((height, index) => (
        <View
          key={`${height}-${index}`}
          style={[
            styles.bar,
            { backgroundColor: color, height: compact ? Math.max(4, height * 0.55) : height },
          ]}
        />
      ))}
    </View>
  );
}

const styles = StyleSheet.create({
  row: {
    minHeight: 30,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 3,
  },
  rowCompact: {
    minHeight: 17,
    gap: 2,
  },
  bar: {
    width: 3,
    borderRadius: 3,
    opacity: 0.9,
  },
});
