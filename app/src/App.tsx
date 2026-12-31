import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { BackupPage } from "./features/backup/BackupPage";
import { devicesApi } from "./features/devices/api";
import { DevicesPage } from "./features/devices/DevicesPage";
import type { DeviceInfo, WifiServerStatus } from "./features/devices/types";
import { HighlightsPage } from "./features/highlights/HighlightsPage";
import { libraryApi } from "./features/library/api";
import { LibraryPage } from "./features/library/LibraryPage";
import type { LibraryResponse } from "./features/library/types";
import { OnboardingModal } from "./features/onboarding/components/OnboardingModal";
import {
  ONBOARDING_STORAGE_KEY,
  shouldAutoOpenOnboarding,
} from "./features/onboarding/state";
import { profilesApi } from "./features/profiles/api";
import { systemApi } from "./features/system/api";
import { AppHeader } from "./shared/components/layout/AppHeader";
import { DragDropOverlay } from "./shared/components/ui/DragDropOverlay";
import { ToastBanner } from "./shared/components/ui/ToastBanner";
import { extractErrorMessage } from "./shared/lib/tauri";
import type { NavTab, Toast } from "./shared/types/common";

export function App() {
  const [tab, setTab] = useState<NavTab>("library");
  const [library, setLibrary] = useState<LibraryResponse | null>(null);
  const [devices, setDevices] = useState<DeviceInfo[]>([]);
  const [wifiStatus, setWifiStatus] = useState<WifiServerStatus | null>(null);
  const [busy, setBusy] = useState(false);
  const [dragOver, setDragOver] = useState(false);
  const [onboardingOpen, setOnboardingOpen] = useState<boolean>(() => {
    try {
      return shouldAutoOpenOnboarding(localStorage.getItem(ONBOARDING_STORAGE_KEY));
    } catch {
      return false;
    }
  });
  const [theme, setTheme] = useState<"light" | "dark">(() => {
    try {
      return localStorage.getItem("lekt-theme") === "dark" ? "dark" : "light";
    } catch {
      return "light";
    }
  });
  const [toast, setToast] = useState<Toast | null>(null);
  const toastTimer = useRef<number | null>(null);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    try {
      localStorage.setItem("lekt-theme", theme);
    } catch {
      // ignore storage errors
    }
  }, [theme]);

  const notify = useCallback((level: Toast["level"], message: string) => {
    setToast({ level, message });
    if (toastTimer.current) {
      window.clearTimeout(toastTimer.current);
    }
    toastTimer.current = window.setTimeout(() => {
      setToast(null);
    }, 4500);
  }, []);

  const refreshLibrary = useCallback(async () => {
    try {
      setLibrary(await libraryApi.getLibrary());
    } catch (err) {
      notify("err", extractErrorMessage(err));
    }
  }, [notify]);

  const handleCloseOnboarding = useCallback(() => {
    setOnboardingOpen(false);
    try {
      localStorage.setItem(ONBOARDING_STORAGE_KEY, "1");
    } catch {
      // ignore storage errors
    }
  }, []);

  const handleImportEpubs = useCallback(async () => {
    setBusy(true);
    try {
      const paths = await systemApi.pickFiles("Add EPUB files", "EPUB books", ["epub"], true);
      if (!paths || paths.length === 0) return;
      const res = await libraryApi.importEpubs(paths);
      await refreshLibrary();
      setTab("library");
      notify(
        res.errors.length > 0 ? "warn" : "ok",
        `Added ${res.imported} EPUB${res.imported === 1 ? "" : "s"}${res.skipped ? `, ${res.skipped} skipped` : ""}`,
      );
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  }, [notify, refreshLibrary]);

  const handleImportCalibre = useCallback(async () => {
    setBusy(true);
    try {
      const dir = await systemApi.pickFolder("Select Calibre library folder");
      if (!dir) return;
      const res = await libraryApi.importFromCalibre(dir);
      await refreshLibrary();
      setTab("library");
      notify(
        res.errors.length > 0 ? "warn" : "ok",
        `Imported ${res.imported} from Calibre${res.skipped ? `, ${res.skipped} skipped` : ""}`,
      );
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  }, [notify, refreshLibrary]);

  const refreshDevices = useCallback(
    async (silent = false) => {
      try {
        const list = await devicesApi.detectDevices();
        setDevices(list);
        if (!silent) {
          const online = list.filter((d) => d.connected).length;
          notify(
            online > 0 ? "ok" : "info",
            online > 0 ? `${online} device${online === 1 ? "" : "s"} ready` : "No devices detected",
          );
        }
      } catch (err) {
        if (!silent) notify("err", extractErrorMessage(err));
      }
    },
    [notify],
  );

  const refreshWifi = useCallback(async () => {
    try {
      setWifiStatus(await devicesApi.getWifiServerStatus());
    } catch {
      // ignore silent status check errors
    }
  }, []);

  useEffect(() => {
    void refreshLibrary();
    void refreshDevices(true);
    void refreshWifi();
    return () => {
      if (toastTimer.current) {
        window.clearTimeout(toastTimer.current);
      }
    };
  }, [refreshLibrary, refreshDevices, refreshWifi]);

  useEffect(() => {
    let unlisten: (() => void) | null = null;
    try {
      void getCurrentWebview()
        .onDragDropEvent(async (event) => {
          const type = event.payload.type;
          if (type === "over" || type === "enter") {
            setDragOver(true);
          } else if (type === "leave") {
            setDragOver(false);
          } else if (type === "drop") {
            setDragOver(false);
            const epubs = event.payload.paths.filter((p) => p.toLowerCase().endsWith(".epub"));
            if (epubs.length === 0) {
              notify("warn", "Drop .epub files to import them");
              return;
            }
            setBusy(true);
            try {
              const res = await libraryApi.importEpubs(epubs);
              await refreshLibrary();
              setTab("library");
              notify(
                res.errors.length > 0 ? "warn" : "ok",
                `Added ${res.imported} EPUB${res.imported === 1 ? "" : "s"}${res.skipped ? `, ${res.skipped} skipped` : ""}`,
              );
            } catch (err) {
              notify("err", extractErrorMessage(err));
            } finally {
              setBusy(false);
            }
          }
        })
        .then((fn) => {
          unlisten = fn;
        })
        .catch(() => {
          // running outside Tauri webview (browser preview)
        });
    } catch {
      // ignore
    }
    return () => {
      if (unlisten) unlisten();
    };
  }, [notify, refreshLibrary]);

  const connectedDevices = useMemo(() => devices.filter((d) => d.connected), [devices]);
  const primaryDevice = connectedDevices[0] ?? null;

  const handleSwitchProfile = async (name: string) => {
    if (!name || name === library?.activeProfile) return;
    setBusy(true);
    try {
      setLibrary(await profilesApi.switchProfile(name));
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleCreateProfile = async (name: string) => {
    setBusy(true);
    try {
      await profilesApi.createProfile(name);
      const res = await profilesApi.switchProfile(name);
      setLibrary(res);
      notify("ok", `Profile "${res.activeProfile}" created`);
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleQuickSync = async () => {
    if (!primaryDevice) return;
    setBusy(true);
    try {
      const res = await devicesApi.syncDevice(
        primaryDevice.id,
        primaryDevice.kind,
        primaryDevice.mountPath,
      );
      await Promise.all([refreshLibrary(), refreshDevices(true)]);
      notify(
        res.warnings.length > 0 ? "warn" : "ok",
        `${primaryDevice.name}: ${res.sentBooks} sent, ${res.pulledProgress} updated`,
      );
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const statusLabel = useMemo(() => {
    if (connectedDevices.length === 1) return connectedDevices[0].name;
    if (connectedDevices.length > 1) return `${connectedDevices.length} devices`;
    if (wifiStatus?.running) return "Wi-Fi";
    return "No device";
  }, [connectedDevices, wifiStatus?.running]);

  const statusHealthy = useMemo(() => {
    if (connectedDevices.some((d) => d.koboHealth && !d.koboHealth.integrityOk)) return "err";
    if (connectedDevices.length > 0 || wifiStatus?.running) return "ok";
    return "off";
  }, [connectedDevices, wifiStatus?.running]);

  return (
    <div className="flex h-screen flex-col overflow-hidden bg-[var(--paper)] text-[var(--ink)]">
      <AppHeader
        tab={tab}
        onSelectTab={setTab}
        activeProfile={library?.activeProfile ?? "Default"}
        profiles={library?.profiles ?? ["Default"]}
        hasLibrary={Boolean(library)}
        busy={busy}
        theme={theme}
        onToggleTheme={() => setTheme((prev) => (prev === "dark" ? "light" : "dark"))}
        onOpenGuide={() => setOnboardingOpen(true)}
        statusLabel={statusLabel}
        statusHealthy={statusHealthy}
        onStatusClick={() => {
          setTab("devices");
          if (connectedDevices.length === 0) void refreshDevices(false);
        }}
        showQuickSync={Boolean(primaryDevice)}
        onQuickSync={() => void handleQuickSync()}
        onSwitchProfile={handleSwitchProfile}
        onCreateProfile={handleCreateProfile}
      />

      <main className="relative flex min-h-0 flex-1 overflow-hidden">
        {tab === "library" && (
          <LibraryPage
            library={library}
            devices={devices}
            busy={busy}
            setBusy={setBusy}
            refreshLibrary={refreshLibrary}
            refreshDevices={refreshDevices}
            notify={notify}
            onImportEpubs={handleImportEpubs}
            onImportCalibre={handleImportCalibre}
            onOpenGuide={() => setOnboardingOpen(true)}
          />
        )}
        {tab === "devices" && (
          <DevicesPage
            devices={devices}
            wifiStatus={wifiStatus}
            busy={busy}
            setBusy={setBusy}
            refreshLibrary={refreshLibrary}
            refreshDevices={refreshDevices}
            setWifiStatus={setWifiStatus}
            refreshWifi={refreshWifi}
            notify={notify}
          />
        )}
        {tab === "highlights" && (
          <HighlightsPage devices={devices} busy={busy} setBusy={setBusy} notify={notify} />
        )}
        {tab === "backup" && (
          <BackupPage
            library={library}
            busy={busy}
            setBusy={setBusy}
            refreshLibrary={refreshLibrary}
            notify={notify}
          />
        )}

        {dragOver && <DragDropOverlay />}
      </main>

      <OnboardingModal
        open={onboardingOpen}
        bookCount={library?.books.length ?? 0}
        activeProfile={library?.activeProfile ?? "Default"}
        busy={busy}
        onClose={handleCloseOnboarding}
        onImportEpubs={handleImportEpubs}
        onImportCalibre={handleImportCalibre}
      />

      {toast && <ToastBanner toast={toast} onDismiss={() => setToast(null)} />}
    </div>
  );
}

export default App;
