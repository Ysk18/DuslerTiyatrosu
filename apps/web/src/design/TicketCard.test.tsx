import { render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router';
import { describe, expect, test } from 'vitest';
import { TicketCard } from './index.ts';

describe('C-TICKET-CARD', () => {
  test('a Film Event ticket is a link read as film, day, time and venue', () => {
    render(
      <MemoryRouter>
        <TicketCard
          film="Past Lives"
          day="Fri 14 Nov"
          time="20:30"
          venue="Kadıköy"
          to="/film-events/e-1"
        />
      </MemoryRouter>,
    );
    expect(
      screen.getByRole('link', { name: 'Past Lives, Fri 14 Nov, 20:30, Kadıköy' }),
    ).toHaveAttribute('href', '/film-events/e-1');
  });

  test('the static ticket is no link: an eyebrow, a title, a line and the stub', () => {
    render(
      <TicketCard
        variant="static"
        eyebrow="Admit one · Verify e-mail"
        title="ada@solaris.test"
        detail="The link works for 24 hours."
        stub={{ value: 24, label: 'hours' }}
        testId="W-AUTH-04.ticket"
      />,
    );

    const ticket = screen.getByTestId('W-AUTH-04.ticket');
    expect(screen.queryByRole('link')).not.toBeInTheDocument();
    expect(ticket).toHaveTextContent('Admit one · Verify e-mail');
    expect(ticket).toHaveTextContent('ada@solaris.test');
    expect(ticket).toHaveTextContent('The link works for 24 hours.');
    expect(ticket).toHaveTextContent('24hours');
  });
});

// WDI-026: the date is the stub, tomorrow and today are said, the ticket page opens on the day.
test('the stub has the weekday, the day and the time; tomorrow is named', () => {
  const next = new Date();
  next.setDate(next.getDate() + 1);
  const part = (options: Intl.DateTimeFormatOptions) => next.toLocaleDateString('en-GB', options);
  const day = `${part({ weekday: 'short' })} ${next.getDate()} ${part({ month: 'short' })}`;
  render(
    <MemoryRouter>
      <TicketCard film="Kairo" day={day} time="21:00" venue="Kadıköy" to="/film-events/e-1" />
    </MemoryRouter>,
  );
  expect(screen.getByText('Tomorrow · Film Event')).toBeInTheDocument();
  expect(screen.getByText(String(next.getDate()))).toBeInTheDocument();
  expect(screen.getByText('21:00')).toBeInTheDocument();
});

test('on the day, Open ticket page is its own link beside the event link', () => {
  render(
    <MemoryRouter>
      <TicketCard
        film="Kairo"
        day="Fri 20 Nov"
        time="21:00"
        venue="Kadıköy"
        to="/film-events/e-1"
        today
        ticketUrl="https://example.com/t"
      />
    </MemoryRouter>,
  );
  const seller = screen.getByRole('link', { name: /Open ticket page/ });
  expect(seller).toHaveAttribute('href', 'https://example.com/t');
  expect(seller).toHaveAttribute('rel', 'noopener noreferrer');
  expect(screen.getByRole('link', { name: /Kairo, today/ })).not.toContainElement(seller);
});
