import type { CSSProperties, KeyboardEvent } from 'react';

import { useCallback, useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { CalendarDays, ChevronLeft, ChevronRight, ChevronsLeft, ChevronsRight } from 'lucide-react';

import { Calendar, DateTrigger, Day, Days, Head, TodayButton, Weekday } from '@/components/ui-kit/DatePicker.styles';
import { useI18n } from '@/i18n/I18n';
import { addDays, addMonths, monthGrid } from '@/utils/calendar';
import { longDate, monthLabel, parseMonth, todayIso, weekdayNames } from '@/utils/dates';

type Props = {
  /** "yyyy-mm-dd". */
  value: string;
  onChange: (value: string) => void;
  ariaLabel: string;
};

const WIDTH = 276;
const HEIGHT = 340;
const EDGE = 8;

const KEY_DAYS: Record<string, number> = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 };

/**
 * A themed replacement for the native date field. Works from the keyboard:
 * arrows move by day and week, Page Up and Down by month, Enter chooses.
 */
const DatePicker = ({ value, onChange, ariaLabel }: Props) => {
  const { t } = useI18n();
  const trigger = useRef<HTMLButtonElement>(null);
  const panel = useRef<HTMLDivElement>(null);
  const [position, setPosition] = useState<CSSProperties | null>(null);
  /** The day the keyboard is on; its month is the one shown. */
  const [active, setActive] = useState(value);

  const open = position !== null;
  const today = todayIso();
  const shown = parseMonth(active.slice(0, 7)) ?? { year: 2000, month: 1 };

  const close = useCallback(() => setPosition(null), []);

  const show = () => {
    const rect = trigger.current?.getBoundingClientRect();
    if (!rect) {
      return;
    }
    const fitsBelow = window.innerHeight - rect.bottom - EDGE >= HEIGHT;
    const top = fitsBelow ? rect.bottom + 4 : Math.max(EDGE, rect.top - HEIGHT - 4);
    const left = Math.max(EDGE, Math.min(rect.left, window.innerWidth - WIDTH - EDGE));
    setPosition({ top, left });
    setActive(value);
  };

  const choose = (day: string) => {
    onChange(day);
    close();
    trigger.current?.focus();
  };

  useEffect(() => {
    if (!open) {
      return;
    }

    const outside = (event: MouseEvent) => {
      const target = event.target as Node;
      if (!panel.current?.contains(target) && !trigger.current?.contains(target)) {
        close();
      }
    };

    document.addEventListener('mousedown', outside);
    document.addEventListener('scroll', close, true);
    window.addEventListener('resize', close);
    window.addEventListener('blur', close);
    return () => {
      document.removeEventListener('mousedown', outside);
      document.removeEventListener('scroll', close, true);
      window.removeEventListener('resize', close);
      window.removeEventListener('blur', close);
    };
  }, [open, close]);

  const onKeyDown = (event: KeyboardEvent<HTMLButtonElement>) => {
    if (!open) {
      if (['ArrowDown', 'ArrowUp', 'Enter', ' '].includes(event.key)) {
        event.preventDefault();
        show();
      }
      return;
    }

    const days = KEY_DAYS[event.key];
    if (days !== undefined) {
      event.preventDefault();
      setActive(current => addDays(current, days));
    } else if (event.key === 'PageUp' || event.key === 'PageDown') {
      event.preventDefault();
      setActive(current => addMonths(current, event.key === 'PageUp' ? -1 : 1));
    } else if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      choose(active);
    } else if (event.key === 'Escape') {
      // Keep a surrounding dialog open: this Escape only closes the calendar.
      event.preventDefault();
      event.stopPropagation();
      close();
    } else if (event.key === 'Tab') {
      close();
    }
  };

  const step = (months: number) => setActive(current => addMonths(current, months));
  const arrows = [
    { months: -12, label: t('date.previousYear'), icon: <ChevronsLeft size={16} /> },
    { months: -1, label: t('month.previous'), icon: <ChevronLeft size={16} /> },
    { months: 1, label: t('month.next'), icon: <ChevronRight size={16} /> },
    { months: 12, label: t('date.nextYear'), icon: <ChevronsRight size={16} /> },
  ];
  const arrow = ({ months, label, icon }: (typeof arrows)[number]) => (
    <button key={months} type="button" aria-label={label} title={label} onClick={() => step(months)}>
      {icon}
    </button>
  );

  return (
    <>
      <DateTrigger
        ref={trigger}
        aria-label={`${ariaLabel}: ${longDate(value)}`}
        aria-haspopup="dialog"
        aria-expanded={open}
        onClick={() => (open ? close() : show())}
        onKeyDown={onKeyDown}
      >
        <span>{longDate(value)}</span>
        <CalendarDays size={15} aria-hidden="true" />
      </DateTrigger>

      {position
        ? createPortal(
            // Keeps the focus on the field, which handles the keyboard.
            <Calendar
              ref={panel}
              role="dialog"
              aria-label={ariaLabel}
              style={position}
              onMouseDown={event => event.preventDefault()}
            >
              <Head>
                {arrows.slice(0, 2).map(arrow)}
                <strong aria-live="polite">{monthLabel(shown)}</strong>
                {arrows.slice(2).map(arrow)}
              </Head>
              <Days>
                {weekdayNames().map(name => (
                  <Weekday key={name}>{name}</Weekday>
                ))}
                {monthGrid(shown).map(day => (
                  <Day
                    key={day}
                    tabIndex={-1}
                    aria-label={longDate(day)}
                    aria-selected={day === value}
                    data-active={day === active}
                    $outside={day.slice(0, 7) !== active.slice(0, 7)}
                    $today={day === today}
                    onClick={() => choose(day)}
                  >
                    {Number(day.slice(8))}
                  </Day>
                ))}
              </Days>
              <TodayButton onClick={() => choose(today)}>{t('date.today')}</TodayButton>
            </Calendar>,
            document.body,
          )
        : null}
    </>
  );
};

export { DatePicker };
