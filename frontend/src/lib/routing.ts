export const routes = {
  home: '/',
  booking: '/booking',
  owner: '/owner',
} as const;

export type AppRoute = 'home' | 'booking' | 'owner' | 'notFound';

const routeByPath: Record<string, AppRoute> = {
  [routes.home]: 'home',
  [routes.booking]: 'booking',
  [routes.owner]: 'owner',
};

export function resolveRoute(pathname: string): AppRoute {
  const normalizedPath = pathname.replace(/\/+$/, '') || routes.home;

  return routeByPath[normalizedPath] ?? 'notFound';
}
