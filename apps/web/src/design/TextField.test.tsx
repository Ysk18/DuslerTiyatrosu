import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { useState } from 'react';
import { describe, expect, test } from 'vitest';
import { TextField } from './index.ts';

function Field(props: Partial<Parameters<typeof TextField>[0]>) {
  const [value, setValue] = useState(props.value ?? '');
  return <TextField label="Invite code" {...props} value={value} onChange={setValue} />;
}

describe('C-TEXT-FIELD', () => {
  test('is labelled and takes typing', async () => {
    render(<Field />);
    const input = screen.getByRole('textbox', { name: 'Invite code' });
    await userEvent.type(input, 'SLW-48');
    expect(input).toHaveValue('SLW-48');
  });

  test('an error is shown under the field and tied with aria-describedby', () => {
    render(<Field error="Codes have 3 letters and 4 digits" />);
    const input = screen.getByRole('textbox', { name: 'Invite code' });
    expect(input).toHaveAttribute('aria-invalid', 'true');
    expect(input).toHaveAccessibleDescription('Codes have 3 letters and 4 digits');
  });

  test('a refusal keeps the text and shows the reason', () => {
    render(<Field value="my text" refusal="This bio can't be saved yet: a blocked word." />);
    const input = screen.getByRole('textbox', { name: 'Invite code' });
    expect(input).toHaveValue('my text');
    expect(input).toHaveAccessibleDescription("This bio can't be saved yet: a blocked word.");
  });

  test('multi-line with a counter that appears near the limit', async () => {
    render(<Field label="Bio" multiline counterLimit={10} />);
    const area = screen.getByRole('textbox', { name: 'Bio' });
    expect(screen.queryByText(/\/ 10/)).not.toBeInTheDocument();
    await userEvent.type(area, '123456789');
    expect(screen.getByText('9 / 10')).toBeInTheDocument();
  });

  test('a password can be shown and hidden', async () => {
    render(<Field label="Password" type="password" />);
    const input = screen.getByLabelText('Password');
    expect(input).toHaveAttribute('type', 'password');
    await userEvent.click(screen.getByRole('button', { name: 'Show password' }));
    expect(input).toHaveAttribute('type', 'text');
    await userEvent.click(screen.getByRole('button', { name: 'Hide password' }));
    expect(input).toHaveAttribute('type', 'password');
  });

  test('the error line carries `<testId>-error` for the acceptance tests', () => {
    const { rerender } = render(
      <TextField label="Password" value="" onChange={() => {}} testId="W-AUTH-02.password" />,
    );
    expect(screen.queryByTestId('W-AUTH-02.password-error')).not.toBeInTheDocument();

    rerender(
      <TextField
        label="Password"
        value=""
        onChange={() => {}}
        testId="W-AUTH-02.password"
        hint="At least 10 characters"
      />,
    );
    expect(screen.queryByTestId('W-AUTH-02.password-error')).not.toBeInTheDocument();

    rerender(
      <TextField
        label="Password"
        value=""
        onChange={() => {}}
        testId="W-AUTH-02.password"
        error="Enter your password"
      />,
    );
    expect(screen.getByTestId('W-AUTH-02.password-error')).toHaveTextContent('Enter your password');
  });

  test('a hidden label stays the accessible name', () => {
    render(<Field label="Search films and people" type="search" hideLabel />);
    expect(screen.getByRole('searchbox', { name: 'Search films and people' })).toBeInTheDocument();
    expect(screen.getByText('Search films and people')).toHaveClass('sr-only');
  });

  test('the show-password button sits beside the input, not over it', () => {
    render(<Field label="Password" type="password" />);
    const input = screen.getByLabelText('Password');
    const button = screen.getByRole('button', { name: 'Show password' });
    // Both in the bordered box, the button after the input in the flow (not positioned on it).
    expect(button.parentElement).toBe(input.parentElement);
    expect(button.className).not.toMatch(/\babsolute\b/);
  });

  test('read-only', () => {
    render(<Field label="E-mail" value="ece@itu.edu.tr" readOnly />);
    expect(screen.getByRole('textbox', { name: 'E-mail' })).toHaveAttribute('readonly');
  });
});
