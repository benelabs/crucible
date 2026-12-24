import { LoaderCircle } from 'lucide-react';

export interface AsyncStatusProps {
  loading: boolean;
  label?: string;
  error?: string | null;
}

export function AsyncStatus({ loading, label = 'Loading…', error }: AsyncStatusProps) {
  if (loading) return <span role="status" className="async-status"><LoaderCircle size={14} className="spin" />{label}</span>;
  if (error) return <span role="alert" className="async-status async-status-error">{error}</span>;
  return null;
}
