// Types of the Solaris API, generated from contracts/openapi.json into schema.ts.
// Do not edit schema.ts by hand: change the Rust types and run `yarn api:generate`.
import type { components, paths } from './schema';

export type { components, paths };

/** Request and response bodies by name, e.g. `Schemas['HealthResponse']`. */
export type Schemas = components['schemas'];
