import React from 'react';
import { AlertTriangle } from 'lucide-react';
import type { ServiceFailure } from '../serviceFailure';

type ServiceErrorNoticeProps = {
  title: string;
  failure: ServiceFailure;
  testId: string;
};

/** Prominent, non-dismissable failure banner. Shown instead of any result. */
export const ServiceErrorNotice: React.FC<ServiceErrorNoticeProps> = ({ title, failure, testId }) => (
  <div className="service-error-notice" role="alert" data-testid={testId}>
    <AlertTriangle size={18} aria-hidden="true" />
    <div>
      <strong>{title}</strong>
      {failure.httpStatus !== null && <span className="service-error-notice__status">HTTP {failure.httpStatus}</span>}
      <p>{failure.message}</p>
    </div>
  </div>
);

export default ServiceErrorNotice;
