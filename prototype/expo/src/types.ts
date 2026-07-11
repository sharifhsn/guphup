export type CallStatus = 'live' | 'scheduled';

export type CallCategory =
  | 'Business'
  | 'Careers'
  | 'Technology'
  | 'Community'
  | 'Wellness'
  | 'Culture';

export type Call = {
  id: string;
  title: string;
  description: string;
  host: string;
  hostInitials: string;
  hostRole: string;
  verified: boolean;
  category: CallCategory;
  language: string;
  participants: number;
  durationMinutes: number;
  minutesRemaining: number;
  status: CallStatus;
  scheduledAt?: string;
  sponsored: boolean;
  sponsor?: string;
  accent: string;
  speakers: string[];
};

export type CalendarEventInput = {
  title: string;
  description: string;
  startDate: Date;
  endDate: Date;
  url?: string;
};

export type CalendarResult = {
  ok: boolean;
  message: string;
};

export type AppRoute =
  | { name: 'home' }
  | { name: 'discover' }
  | { name: 'start' }
  | { name: 'advertise' }
  | { name: 'details'; call: Call }
  | { name: 'live'; call: Call; role: 'host' | 'listener' }
  | { name: 'scheduled'; call: Call };
