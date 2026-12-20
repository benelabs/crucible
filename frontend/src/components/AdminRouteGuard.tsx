import type { ReactNode } from 'react';

export interface PortalUser {
  authenticated: boolean;
  role?: string;
}

export interface AdminRouteGuardProps {
  user: PortalUser | null;
  children: ReactNode;
  fallback?: ReactNode;
}

/** Keeps privileged dashboard content out of the tree for unauthenticated users. */
export function canAccessAdmin(user: PortalUser | null): boolean {
  return Boolean(user?.authenticated && user.role === 'admin');
}

export function AdminRouteGuard({ user, children, fallback }: AdminRouteGuardProps) {
  if (canAccessAdmin(user)) return <>{children}</>;

  return (
    <section className="container-panel admin-route-denied" role="alert" data-testid="admin-route-denied">
      <h2>Admin access required</h2>
      <p>You must be signed in with an administrator role to view this page.</p>
      {fallback}
    </section>
  );
}

