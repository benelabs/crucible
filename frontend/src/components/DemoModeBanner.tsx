import React from 'react';
import { FlaskConical } from 'lucide-react';
import { useDemoMode } from '../hooks/useDemoMode';

/** Visible-to-users indicator that mock/demo data is active. Renders nothing when demo mode is off. */
export const DemoModeBanner: React.FC = () => {
  const demoMode = useDemoMode();
  if (!demoMode) return null;

  return (
    <div className="demo-mode-badge" data-testid="demo-mode-badge" role="status">
      <FlaskConical size={13} />
      Demo Mode — simulated data
    </div>
  );
};
