import { MaterialCommunityIcons } from '@expo/vector-icons';
import { useMemo, useState } from 'react';
import { Pressable, StyleSheet, Text, TextInput, useWindowDimensions, View } from 'react-native';
import { AppHeader } from '../components/AppHeader';
import { CallCard } from '../components/CallCard';
import { ScreenShell } from '../components/ScreenShell';
import { categories, liveCalls } from '../data/calls';
import { colors, font, radii } from '../theme';
import { Call } from '../types';

type Props = {
  onBack: () => void;
  onOpenCall: (call: Call) => void;
  onProfile: () => void;
};

export function DiscoverScreen({ onBack, onOpenCall, onProfile }: Props) {
  const [selected, setSelected] = useState<(typeof categories)[number]>('All');
  const [query, setQuery] = useState('');
  const { width } = useWindowDimensions();
  const desktop = width >= 850;

  const filtered = useMemo(() => {
    const normalized = query.trim().toLowerCase();
    return liveCalls.filter((call) => {
      const inCategory = selected === 'All' || call.category === selected;
      const inSearch =
        !normalized ||
        call.title.toLowerCase().includes(normalized) ||
        call.host.toLowerCase().includes(normalized) ||
        call.description.toLowerCase().includes(normalized);
      return inCategory && inSearch;
    });
  }, [query, selected]);

  return (
    <ScreenShell>
      <AppHeader title="Join a Call" onBack={onBack} onProfile={onProfile} />
      <View style={styles.headingRow}>
        <View>
          <Text style={styles.eyebrow}>DISCOVER LIVE CONVERSATIONS</Text>
          <Text style={styles.title}>Find your next call.</Text>
          <Text style={styles.subtitle}>Listen quietly, raise your hand or join the conversation.</Text>
        </View>
        <View style={styles.liveTotal}>
          <View style={styles.liveDot} />
          <Text style={styles.liveTotalNumber}>{liveCalls.length}</Text>
          <Text style={styles.liveTotalLabel}>LIVE</Text>
        </View>
      </View>

      <View style={styles.searchWrap}>
        <MaterialCommunityIcons name="magnify" size={21} color={colors.muted} />
        <TextInput
          accessibilityLabel="Search calls"
          value={query}
          onChangeText={setQuery}
          placeholder="Search by topic, host or keyword"
          placeholderTextColor={colors.muted}
          style={styles.searchInput}
        />
        {query.length > 0 && (
          <Pressable onPress={() => setQuery('')}>
            <MaterialCommunityIcons name="close-circle" size={19} color={colors.muted} />
          </Pressable>
        )}
      </View>

      <View style={styles.chips}>
        {categories.map((category) => {
          const active = selected === category;
          return (
            <Pressable
              key={category}
              onPress={() => setSelected(category)}
              style={[styles.chip, active && styles.chipActive]}
            >
              <Text style={[styles.chipText, active && styles.chipTextActive]}>{category}</Text>
            </Pressable>
          );
        })}
      </View>

      <View style={styles.resultsHeader}>
        <Text style={styles.resultsText}>{filtered.length} calls found</Text>
        <View style={styles.sort}>
          <MaterialCommunityIcons name="sort" size={16} color={colors.muted} />
          <Text style={styles.sortText}>Most listeners</Text>
        </View>
      </View>

      <View style={[styles.grid, desktop && styles.gridDesktop]}>
        {filtered.map((call) => (
          <View key={call.id} style={desktop ? styles.gridItem : styles.listItem}>
            <CallCard call={call} onPress={onOpenCall} />
          </View>
        ))}
      </View>

      {filtered.length === 0 && (
        <View style={styles.empty}>
          <MaterialCommunityIcons name="message-text-outline" size={38} color={colors.muted} />
          <Text style={styles.emptyTitle}>No live calls found</Text>
          <Text style={styles.emptyText}>Try another keyword or category.</Text>
        </View>
      )}
    </ScreenShell>
  );
}

const styles = StyleSheet.create({
  headingRow: {
    marginTop: 42,
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'flex-end',
    gap: 20,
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
    lineHeight: 43,
    letterSpacing: -1.6,
  },
  subtitle: {
    marginTop: 8,
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 14,
  },
  liveTotal: {
    width: 88,
    height: 72,
    borderRadius: radii.lg,
    backgroundColor: colors.panel,
    borderWidth: 1,
    borderColor: colors.border,
    alignItems: 'center',
    justifyContent: 'center',
  },
  liveDot: {
    position: 'absolute',
    top: 10,
    right: 10,
    width: 7,
    height: 7,
    borderRadius: 5,
    backgroundColor: colors.coral,
  },
  liveTotalNumber: {
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 22,
  },
  liveTotalLabel: {
    marginTop: 1,
    color: colors.coral,
    fontFamily: font.bold,
    fontSize: 8,
    letterSpacing: 1.3,
  },
  searchWrap: {
    marginTop: 32,
    minHeight: 56,
    paddingHorizontal: 18,
    borderRadius: radii.md,
    backgroundColor: colors.panel,
    borderWidth: 1,
    borderColor: colors.border,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
  },
  searchInput: {
    flex: 1,
    color: colors.cream,
    fontFamily: font.regular,
    fontSize: 14,
    outlineStyle: 'none',
  } as never,
  chips: {
    marginTop: 16,
    flexDirection: 'row',
    flexWrap: 'wrap',
    gap: 8,
  },
  chip: {
    paddingVertical: 9,
    paddingHorizontal: 14,
    borderRadius: radii.pill,
    borderWidth: 1,
    borderColor: colors.border,
    backgroundColor: 'rgba(255,255,255,0.02)',
  },
  chipActive: {
    borderColor: colors.amber,
    backgroundColor: colors.amber,
  },
  chipText: {
    color: colors.muted,
    fontFamily: font.medium,
    fontSize: 11,
  },
  chipTextActive: {
    color: colors.ink,
    fontFamily: font.bold,
  },
  resultsHeader: {
    marginTop: 34,
    marginBottom: 14,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
  },
  resultsText: {
    color: colors.creamMuted,
    fontFamily: font.medium,
    fontSize: 12,
  },
  sort: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 5,
  },
  sortText: {
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 11,
  },
  grid: {
    gap: 14,
  },
  gridDesktop: {
    flexDirection: 'row',
    flexWrap: 'wrap',
  },
  gridItem: {
    width: '32%',
    minHeight: 260,
  },
  listItem: {
    minHeight: 250,
  },
  empty: {
    marginTop: 50,
    padding: 40,
    alignItems: 'center',
  },
  emptyTitle: {
    marginTop: 12,
    color: colors.cream,
    fontFamily: font.bold,
    fontSize: 17,
  },
  emptyText: {
    marginTop: 5,
    color: colors.muted,
    fontFamily: font.regular,
    fontSize: 13,
  },
});
