import { Platform } from 'react-native';

export const colors = {
  ink: '#07111F',
  navy: '#0A1728',
  navySoft: '#102238',
  panel: '#12253A',
  panelLight: '#17304A',
  cream: '#FFF7E8',
  creamMuted: '#E7DCC8',
  white: '#FFFFFF',
  amber: '#FFB547',
  amberDeep: '#F58A36',
  coral: '#FF725E',
  mint: '#5AD7B5',
  sky: '#70C8FF',
  purple: '#9C8CFF',
  muted: '#8DA1B7',
  border: 'rgba(255,255,255,0.10)',
  borderStrong: 'rgba(255,255,255,0.18)',
  overlay: 'rgba(3, 9, 17, 0.72)',
};

export const radii = {
  sm: 10,
  md: 16,
  lg: 24,
  xl: 34,
  pill: 999,
};

export const font = {
  regular: Platform.select({ ios: 'Avenir Next', android: 'sans-serif', default: 'system-ui' }),
  medium: Platform.select({ ios: 'Avenir Next Medium', android: 'sans-serif-medium', default: 'system-ui' }),
  bold: Platform.select({ ios: 'Avenir Next Demi Bold', android: 'sans-serif-medium', default: 'system-ui' }),
  display: Platform.select({ ios: 'Avenir Next Bold', android: 'sans-serif', default: 'system-ui' }),
};

export const shadow = Platform.select({
  web: {
    boxShadow: '0 24px 70px rgba(0,0,0,0.28)',
  } as object,
  default: {
    shadowColor: '#000',
    shadowOffset: { width: 0, height: 18 },
    shadowOpacity: 0.28,
    shadowRadius: 30,
    elevation: 18,
  },
});
