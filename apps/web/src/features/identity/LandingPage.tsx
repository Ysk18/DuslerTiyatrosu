import { Link } from 'react-router';
import { buttonStyles, linkStyle } from './styles.ts';

/** W-AUTH-01 · Landing: what logged-out visitors see at the root address. */
export default function LandingPage() {
  return (
    <section data-testid="W-AUTH-01" className="flex flex-1 flex-col gap-6 py-16">
      <h1 className="text-5xl font-extrabold uppercase">Every profile is a small cinema</h1>
      <div className="flex flex-wrap items-center gap-4">
        <Link
          to="/register"
          data-testid="W-AUTH-01.create-account"
          className={buttonStyles.primary}
        >
          Create account
        </Link>
        <Link to="/login" data-testid="W-AUTH-01.log-in" className={linkStyle}>
          Log in
        </Link>
      </div>
    </section>
  );
}
