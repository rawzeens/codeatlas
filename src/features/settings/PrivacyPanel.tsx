export function PrivacyPanel() {
  return (
    <section className="space-y-3 rounded-md border border-border bg-surface p-5">
      <h2 className="text-sm font-semibold">Data and privacy</h2>
      <p className="text-sm leading-relaxed text-muted">
        CodeAtlas does not upload your source code. All repository analysis and
        storage remain on this device.
      </p>
    </section>
  );
}
