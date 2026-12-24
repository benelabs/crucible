# Frontend security audit notes

## Rendering of untrusted compiler logs, ABI values, and event payloads (2026-12)

Audited every place `frontend/src` renders text derived from user-pasted contract
source, backend compiler/analyzer output, contract ABI data, or event-feed
payloads, tracing beyond the three files named in the original ticket to every
call site these values flow into. Searched the whole tree for
`dangerouslySetInnerHTML`, `eval(`, `new Function(`, and any `href`/`src`
built from dynamic data.

**Finding: no exploitable sink in these data flows.**

- `App.tsx` renders `compileResult.logs`, `compileResult.wasmHash`,
  `analyzeResult`'s fields, etc. entirely through ordinary JSX `{...}`
  interpolation (e.g. `<pre className="terminal-log-output">{compileResult.logs}</pre>`
  at `App.tsx:323`), which React escapes by default. No raw-HTML or `eval`
  path exists for this data.
- `ContractAbiExplorer.tsx` renders ABI function names/args/return types and
  simulated execution results the same way — plain JSX text interpolation
  throughout, no `dangerouslySetInnerHTML`/`href`/`eval`. (Note: today this
  component's ABI data is a hardcoded local `CONTRACT_ABIS` array, not yet
  wired to real user-pasted/compiled contract data — see #1426-adjacent work
  on the simulator; this audit covers the current rendering path, which would
  stay safe once a real ABI source is wired in, since it's still plain JSX.)
- `eventFeed.ts` is a pure data/type module (event templates, no rendering).
  Its consumer, `EventListenerDashboard.tsx`, also renders every event field
  through plain JSX interpolation — no unsafe sink.
- The only `dangerouslySetInnerHTML` anywhere in the frontend is in
  `ContractFlowchartVisualizer.tsx:101`, rendering SVG markup built by
  `contractFlowchart.ts`'s `toSvg()`. Every dynamic string injected into that
  markup (state labels, transition labels, the spec name used in the
  `aria-label`) is passed through `escapeXml()` (`contractFlowchart.ts:66-73`,
  which escapes `& < > " '`) before concatenation. `inferFlowchart()`
  (`contractFlowchart.ts:314`), which would derive a spec from a real
  contract's ABI function list, exists but is not currently called from
  anywhere in the app — `App.tsx:256` always renders
  `<ContractFlowchartVisualizer />` with no `spec` prop, i.e. the static
  built-in `SAMPLE_FLOWCHART`. If `inferFlowchart` output is ever wired into
  this component in the future, it remains safe as long as `toSvg()`'s
  existing `escapeXml()` calls stay in place — worth a quick re-check at that
  point, not before.

Not in scope for this ticket but noted for completeness: `WalletConnector.tsx:242`
renders an `href`/`target="_blank"` link, but its `url` comes from a static
local wallet-provider list, not from compiler output, ABI data, or event
payloads.

No code changes were needed for this audit; this file exists so the next
audit doesn't have to re-derive the same data-flow tracing from scratch.
