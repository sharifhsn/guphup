import { Linking } from 'react-native';
import { CalendarEventInput, CalendarResult } from '../types';

function googleDate(date: Date) {
  return date.toISOString().replace(/[-:]/g, '').replace(/\.\d{3}/, '');
}

export async function addCallToCalendar(event: CalendarEventInput): Promise<CalendarResult> {
  const url =
    'https://calendar.google.com/calendar/render?action=TEMPLATE' +
    `&text=${encodeURIComponent(event.title)}` +
    `&details=${encodeURIComponent(`${event.description}\n\n${event.url ?? ''}`)}` +
    `&dates=${googleDate(event.startDate)}/${googleDate(event.endDate)}`;

  try {
    await Linking.openURL(url);
    return { ok: true, message: 'Calendar opened with your call details.' };
  } catch {
    return { ok: false, message: 'We could not open your calendar.' };
  }
}
