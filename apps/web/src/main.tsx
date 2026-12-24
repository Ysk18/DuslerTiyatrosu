import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { createBrowserRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import './index.css';
import { startSession } from './api/session.ts';
import { appRoutes } from './app/router.tsx';
import { Splash } from './app/splash.ts';

const router = createBrowserRouter(appRoutes);

// Signs the user back in when the browser still has a valid refresh cookie.
void startSession();

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <RouterProvider router={router} />
    <Splash />
  </StrictMode>,
);
