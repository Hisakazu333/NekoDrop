import type {
  AppearanceMode, BusyMode, ComposerMode, QueuedSend, ReceivePolicyMode, TransferMetrics
} from "./helpers";
import type { SendOutcome } from "./send";
import type { UpdateInfo } from "../updateCheck";
import type {
  AppSnapshot, DeviceDto, DiscoveryStatusDto, LocalBridgeAuthorizationDto, LocalBridgePendingActionDto,
  LocalBridgePendingActionResultDto, LocalBridgeRuntimeStatusDto, ManualBundleCreateDto, PendingPairingRequestDto, PendingReceiveOfferDto,
  ReceivePortDiagnosticsDto, ReceivedBundleDto, ReceiveReportDto, ReceiveSessionDto, SendReportDto, TrustedDeviceDto,
  TransferDto, TransferPlanDto, TransferScanProgressDto, TransferStatusDto
} from "../types";

export interface AppContextType {
  snapshot: AppSnapshot | null;
  selectedPaths: string[];
  manualPaths: string;
  manualBundleType: string;
  manualBundleSourcePath: string;
  manualBundleDisplayName: string;
  manualBundleSourceApp: string;
  createdManualBundle: ManualBundleCreateDto | null;
  connectionCode: string;
  receiveDir: string;
  receivePolicy: ReceivePolicyMode;
  bindPort: string;
  deviceNameInput: string;
  plan: TransferPlanDto | null;
  scanStatus: TransferScanProgressDto | null;
  sendReport: SendReportDto | null;
  nearbyDevices: DeviceDto[];
  discoveryStatus: DiscoveryStatusDto | null;
  receiveSession: ReceiveSessionDto | null;
  receiveDiagnostics: ReceivePortDiagnosticsDto | null;
  receiveStatus: string | null;
  receiveReport: ReceiveReportDto | null;
  pendingReceiveOffer: PendingReceiveOfferDto | null;
  pendingPairingRequest: PendingPairingRequestDto | null;
  transferStatus: TransferStatusDto | null;
  sendTransferStatus: TransferStatusDto | null;
  receiveTransferStatus: TransferStatusDto | null;
  transfers: TransferDto[];
  trustedDevices: TrustedDeviceDto[];
  stagedBundles: ReceivedBundleDto[];
  selectedTransferId: string | null;
  selectedDeviceId: string | null;
  selectedDeviceSnapshot: DeviceDto | null;
  selectedDevice: DeviceDto | null;
  connectionCodeOpen: boolean;
  localBridgeStatus: LocalBridgeRuntimeStatusDto | null;
  localBridgeAuthorizations: LocalBridgeAuthorizationDto[];
  localBridgePendingActions: LocalBridgePendingActionDto[];
  localBridgeActionResults: LocalBridgePendingActionResultDto[];
  localBridgeCheck: string | null;
  localBridgeAuthorizationCode: string;
  mode: ComposerMode;
  appearance: AppearanceMode;
  locale: import("../i18n").Locale;
  dragActive: boolean;
  dragDropReady: boolean;
  busy: BusyMode | null;
  error: string | null;
  toast: string | null;
  transferMetrics: TransferMetrics;

  setManualPaths: (val: string) => void;
  setManualBundleType: (val: string) => void;
  setManualBundleDisplayName: (val: string) => void;
  setManualBundleSourceApp: (val: string) => void;
  setConnectionCode: (val: string) => void;
  setBindPort: (val: string) => void;
  setDeviceNameInput: (val: string) => void;
  setSelectedTransferId: (val: string | null) => void;
  setSelectedDeviceId: (val: string | null) => void;
  setConnectionCodeOpen: (val: boolean) => void;
  setLocalBridgeAuthorizationCode: (val: string) => void;
  setMode: (mode: ComposerMode) => void;
  setAppearance: (updater: AppearanceMode | ((curr: AppearanceMode) => AppearanceMode)) => void;
  setLocale: (next: import("../i18n").Locale) => void;
  t: (text: string, vars?: Record<string, string | number>) => string;
  setError: (val: string | null) => void;
  setToast: (val: string | null) => void;

  refreshSnapshot: () => Promise<void>;
  refreshReceiveState: (options?: { includeDiagnostics?: boolean; includeDirectoryState?: boolean }) => Promise<void>;
  pickFiles: () => Promise<void>;
  pickFolders: () => Promise<void>;
  chooseManualBundleSourceDir: () => Promise<void>;
  createManualBundleForSend: () => Promise<void>;
  removePath: (path: string) => void;
  clearQueue: () => void;
  chooseReceiveDir: () => Promise<void>;
  saveReceiveDir: () => Promise<void>;
  saveReceivePort: () => Promise<void>;
  updateReceivePolicy: (policy: ReceivePolicyMode) => Promise<void>;
  sendLimitInput: string;
  setSendLimitInput: (value: string) => void;
  saveSendLimit: (overrideKbps?: number) => Promise<void>;
  updateOrganizeByDevice: (enabled: boolean) => Promise<void>;
  updateIrohReceiveMode: (mode: "off" | "direct" | "relay") => Promise<void>;
  updateInfo: UpdateInfo | null;
  saveDeviceName: () => Promise<void>;
  openPath: (path: string) => Promise<void>;
  scanPaths: (paths?: string[], manual?: string) => Promise<void>;
  startReceive: (options?: { receiveDirOverride?: string; receivePortOverride?: number; silent?: boolean }) => Promise<void>;
  stopReceive: () => Promise<void>;
  sendFilesToDevice: (device: DeviceDto) => Promise<void>;
  sendCurrentTransfer: (textSnippet?: string) => Promise<SendOutcome>;
  sendDroppedPathsTo: (device: DeviceDto, paths: string[]) => Promise<void>;
  sendQueue: QueuedSend[];
  pauseCurrentTransfer: () => Promise<void>;
  resumeQueuedSendById: (id: string) => void;
  cancelQueuedSend: (id: string) => void;
  clearSendQueue: () => void;
  cancelCurrentTransfer: (direction: "send" | "receive") => Promise<boolean>;
  resendTransfer: (transfer: TransferDto) => Promise<void>;
  openTransferLocation: (transfer: TransferDto) => Promise<void>;
  deleteTransfer: (transfer: TransferDto) => Promise<void>;
  clearTransferHistory: () => Promise<void>;
  requestPairing: (device: DeviceDto) => Promise<void>;
  respondPairingRequest: (accept: boolean) => Promise<void>;
  forgetTrustedDevice: (device: TrustedDeviceDto) => Promise<void>;
  setTrustedDeviceAlias: (deviceId: string, alias: string) => Promise<void>;
  autoCopyTextSnippets: boolean;
  setTextSnippetAutoCopy: (enabled: boolean) => void;
  respondReceiveOffer: (accept: boolean) => Promise<void>;
  copyConnectionCode: () => Promise<void>;

  // 本地桥方法 / Local Bridge Methods
  runLocalBridgeSelfCheck: () => Promise<void>;
  confirmLocalBridgeAuthorization: () => Promise<void>;
  removeLocalBridgePendingAction: (action: LocalBridgePendingActionDto) => Promise<void>;
  respondLocalBridgePendingAction: (action: LocalBridgePendingActionDto, accept: boolean) => Promise<void>;
  revokeLocalBridgeAuthorization: (auth: LocalBridgeAuthorizationDto, scope: string) => Promise<void>;
  pruneLocalBridgeAuthorizations: () => Promise<void>;
  importCurrentStagedBundle: (bundle: ReceivedBundleDto, conflictStrategy?: string) => Promise<void>;
  rollbackCurrentBundle: (bundle: ReceivedBundleDto) => Promise<void>;
  deleteCurrentStagedBundle: (bundle: ReceivedBundleDto) => Promise<void>;
}
