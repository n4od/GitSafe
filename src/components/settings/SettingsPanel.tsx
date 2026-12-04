import { useEffect, useState } from "react";
import type { ReactNode } from "react";
import { FolderOpen, X } from "lucide-react";
import { Button } from "@/components/primitives/Button";
import { Card, CardBody, CardFooter, CardHeader } from "@/components/primitives/Card";
import { ProgressBar } from "@/components/primitives/ProgressBar";
import { Spinner } from "@/components/primitives/Spinner";
import type { SettingsView } from "@/lib/bindings/SettingsView";
import { chooseFolder, getSettings, saveSettings } from "@/lib/settings-commands";
import { toast } from "@/stores/toasts";
import { useUpdateStore } from "@/stores/update";

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : "Something went wrong.";
}

export function SettingsPanel({ onClose }: { onClose: () => void }) {
  const [draft, setDraft] = useState<SettingsView | null>(null);
  const [saving, setSaving] = useState(false);

  const version = useUpdateStore((store) => store.version);
  const phase = useUpdateStore((store) => store.phase);
  const available = useUpdateStore((store) => store.available);
  const progress = useUpdateStore((store) => store.progress);
  const installing = useUpdateStore((store) => store.installing);
  const updateError = useUpdateStore((store) => store.error);
  const retryable = useUpdateStore((store) => store.retryable);
  const check = useUpdateStore((store) => store.check);
  const install = useUpdateStore((store) => store.install);
  const loadVersion = useUpdateStore((store) => store.loadVersion);

  useEffect(() => {
    void loadVersion();
  }, [loadVersion]);

  useEffect(() => {
    let active = true;
    void getSettings()
      .then((settings) => {
        if (active) setDraft(settings);
      })
      .catch((error: unknown) => {
        toast("error", "Could not load settings", messageOf(error));
      });
    return () => {
      active = false;
    };
  }, []);

  function update<K extends keyof SettingsView>(key: K, value: SettingsView[K]): void {
    setDraft((current) => (current ? { ...current, [key]: value } : current));
  }

  function pickFolder(): void {
    void chooseFolder()
      .then((folder) => {
        if (folder) update("destination", folder);
      })
      .catch((error: unknown) => {
        toast("error", "Could not open the folder picker", messageOf(error));
      });
  }

  function save(): void {
    if (!draft) return;
    setSaving(true);
    void saveSettings(draft)
      .then(() => {
        toast("success", "Settings saved");
        onClose();
      })
      .catch((error: unknown) => {
        toast("error", "Could not save settings", messageOf(error));
      })
      .finally(() => {
        setSaving(false);
      });
  }

  // Only meaningful once `Content-Length` is known; otherwise the UI says
  // "Downloading..." without inventing a number.
  const percent =
    progress && progress.total && progress.total > 0
      ? Math.min(100, Math.round((progress.downloaded / progress.total) * 100))
      : null;

  return (
    <div
      className="fixed inset-0 z-40 grid place-items-center bg-black/50 p-6"
      role="dialog"
      aria-modal="true"
      aria-label="Settings"
    >
      <Card className="flex max-h-[85vh] w-full max-w-lg flex-col overflow-hidden">
        <CardHeader>
          <span className="text-xs font-medium text-ink-soft">Settings</span>
          <Button
            className="ml-auto"
            variant="ghost"
            size="sm"
            aria-label="Close settings"
            onClick={onClose}
          >
            <X className="size-3.5" />
          </Button>
        </CardHeader>
        <CardBody className="min-h-0 flex-1 space-y-4 overflow-auto text-xs">
          {draft === null ? (
            <div className="flex items-center gap-2 text-ink-muted">
              <Spinner className="size-3.5" />
              Loading…
            </div>
          ) : (
            <>
              <Field label="Backup folder">
                <div className="flex items-center gap-2">
                  <span
                    className="selectable flex-1 truncate rounded-control bg-overlay px-2.5 py-1.5 font-mono text-[11px] text-ink"
                    title={draft.destination}
                  >
                    {draft.destination}
                  </span>
                  <Button
                    variant="secondary"
                    size="sm"
                    leadingIcon={<FolderOpen className="size-3.5" />}
                    onClick={pickFolder}
                  >
                    Choose
                  </Button>
                </div>
              </Field>

              <Toggle
                label="Back up on a schedule"
                checked={draft.scheduleEnabled}
                onChange={(value) => {
                  update("scheduleEnabled", value);
                }}
              />
              <Field label="Hours between scheduled runs">
                <NumberInput
                  value={draft.scheduleIntervalHours}
                  min={1}
                  max={168}
                  onChange={(value) => {
                    update("scheduleIntervalHours", value);
                  }}
                />
              </Field>
              <Toggle
                label="Back up once when the app starts"
                checked={draft.backupOnLaunch}
                onChange={(value) => {
                  update("backupOnLaunch", value);
                }}
              />

              <Toggle
                label="Notifications"
                checked={draft.notificationsEnabled}
                onChange={(value) => {
                  update("notificationsEnabled", value);
                }}
              />
              <Field label="Quiet hours (0–23, local time)">
                <div className="flex items-center gap-2">
                  <NumberInput
                    value={draft.quietHoursFrom}
                    min={0}
                    max={23}
                    onChange={(value) => {
                      update("quietHoursFrom", value);
                    }}
                  />
                  <span className="text-ink-muted">to</span>
                  <NumberInput
                    value={draft.quietHoursTo}
                    min={0}
                    max={23}
                    onChange={(value) => {
                      update("quietHoursTo", value);
                    }}
                  />
                </div>
              </Field>

              <Field label="Backups to keep per repository">
                <NumberInput
                  value={draft.retentionPerRepo}
                  min={1}
                  max={1000}
                  onChange={(value) => {
                    update("retentionPerRepo", value);
                  }}
                />
              </Field>

              <Toggle
                label="Start GitSafe when I sign in"
                checked={draft.autostart}
                onChange={(value) => {
                  update("autostart", value);
                }}
              />
              <Toggle
                label="Keep GitSafe in the tray when the window is closed"
                checked={draft.closeToTray}
                onChange={(value) => {
                  update("closeToTray", value);
                }}
              />

              <Toggle
                label="Check for updates when the app starts"
                checked={draft.checkUpdatesOnLaunch}
                onChange={(value) => {
                  update("checkUpdatesOnLaunch", value);
                }}
              />

              <div className="space-y-1.5">
                <div className="text-[11px] font-medium text-ink-soft">Updates</div>
                <p className="text-[12px] text-ink">
                  Version <span className="font-mono">{version ?? "-"}</span>
                  {phase === "checking"
                    ? " - checking..."
                    : phase === "current"
                      ? " - up to date."
                      : phase === "available" && available
                        ? ` - ${available.version} is available.`
                        : null}
                </p>

                {phase === "installing" ? (
                  installing ? (
                    <p className="flex items-center gap-2 text-[12px] text-ink">
                      <Spinner className="size-3.5" />
                      Installing {available?.version ?? "the update"} — the app will
                      restart.
                    </p>
                  ) : (
                    <div className="space-y-1.5">
                      <p className="text-[12px] text-ink">
                        Downloading {available?.version ?? "the update"}
                        {percent === null ? "…" : ` — ${percent}%`}
                      </p>
                      {percent === null ? null : (
                        <ProgressBar
                          value={progress?.downloaded ?? 0}
                          max={progress?.total ?? 100}
                          label="Update download progress"
                          className="h-1.5"
                        />
                      )}
                    </div>
                  )
                ) : null}

                {updateError ? (
                  <p role="alert" className="text-[11px] text-bad">
                    {updateError}
                    {retryable ? " Try again in a moment." : null}
                  </p>
                ) : null}
                <div className="flex items-center gap-2">
                  <Button
                    variant="secondary"
                    size="sm"
                    loading={phase === "checking"}
                    disabled={phase === "installing"}
                    onClick={() => {
                      void check();
                    }}
                  >
                    Check for updates
                  </Button>
                  {phase === "available" && available ? (
                    <Button
                      variant="primary"
                      size="sm"
                      onClick={() => {
                        void install();
                      }}
                    >
                      Install {available.version}
                    </Button>
                  ) : null}
                </div>
              </div>

              <p className="text-[11px] leading-5 text-ink-muted">
                Two backups run at a time. Scheduled runs skip repositories backed up in
                the last 20 hours.
              </p>
            </>
          )}
        </CardBody>
        {draft !== null ? (
          <CardFooter>
            <Button variant="ghost" onClick={onClose}>
              Cancel
            </Button>
            <Button variant="primary" loading={saving} onClick={save}>
              Save
            </Button>
          </CardFooter>
        ) : null}
      </Card>
    </div>
  );
}

function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="space-y-1.5">
      <div className="text-[11px] font-medium text-ink-soft">{label}</div>
      {children}
    </div>
  );
}

function Toggle({
  label,
  checked,
  onChange,
}: {
  label: string;
  checked: boolean;
  onChange: (value: boolean) => void;
}) {
  return (
    <label className="flex cursor-pointer items-center gap-2">
      <input
        type="checkbox"
        checked={checked}
        onChange={(event) => onChange(event.target.checked)}
        className="size-3.5 accent-accent"
      />
      <span className="text-[12px] text-ink">{label}</span>
    </label>
  );
}

function NumberInput({
  value,
  min,
  max,
  onChange,
}: {
  value: number;
  min: number;
  max: number;
  onChange: (value: number) => void;
}) {
  return (
    <input
      type="number"
      value={value}
      min={min}
      max={max}
      onChange={(event) => onChange(Number(event.target.value))}
      className="h-7 w-20 rounded-control bg-overlay px-2 text-xs text-ink focus-visible:outline-none"
    />
  );
}
