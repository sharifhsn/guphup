import * as Calendar from 'expo-calendar';
import { Platform } from 'react-native';
import { CalendarEventInput, CalendarResult } from '../types';

export async function addCallToCalendar(event: CalendarEventInput): Promise<CalendarResult> {
  try {
    const permission = await Calendar.requestCalendarPermissions();
    if (permission.status !== 'granted') {
      return { ok: false, message: 'Calendar access was not granted.' };
    }

    const calendars = await Calendar.getCalendars(Calendar.EntityTypes.EVENT);
    const target =
      Platform.OS === 'ios'
        ? Calendar.getDefaultCalendarSync()
        : calendars.find((calendar) => calendar.isPrimary && calendar.allowsModifications) ??
          calendars.find((calendar) => calendar.allowsModifications);

    if (!target) {
      return { ok: false, message: 'No writable calendar was found on this device.' };
    }

    const result = await target.addEventWithForm({
      title: event.title,
      notes: event.description,
      startDate: event.startDate,
      endDate: event.endDate,
      url: event.url,
      alarms: [{ relativeOffset: -10 }],
    });

    return result.action === 'canceled'
      ? { ok: false, message: 'Calendar event was not saved.' }
      : { ok: true, message: 'Call added to your calendar.' };
  } catch {
    return { ok: false, message: 'Calendar is unavailable on this device.' };
  }
}
