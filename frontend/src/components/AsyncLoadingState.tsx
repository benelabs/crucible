export function AsyncLoadingState({ label = 'Loading…' }: { label?: string }) {
  return <div role="status" aria-live="polite" className="rounded-lg border border-white/10 bg-slate-900/60 p-4 text-sm text-slate-300" data-testid="async-loading"><span aria-hidden="true" className="mr-2 inline-block h-4 w-4 animate-spin rounded-full border-2 border-slate-500 border-t-cyan-400" />{label}</div>;
}
