import type {
  LocalLlmHelloResponse as LocalLlmHelloResponseDto,
  QaEntry as QaEntryDto,
  QaThreadDetail as QaThreadDetailDto,
  QaThreadStatus as QaThreadStatusDto,
} from "@/bindings";

export type LocalLlmHelloResponse = LocalLlmHelloResponseDto;
export type QaEntry = QaEntryDto;
export type QaThreadDetail = QaThreadDetailDto;
export type QaThreadStatus = QaThreadStatusDto;

export type BootPhase = "checking" | "provisioning" | "ready" | "error";

export type ModelCategory = "stt" | "llm" | "tts";

export type CategoryLifecycleStatus =
  | "queued"
  | "downloading"
  | "installing"
  | "verifying"
  | "ready"
  | "failed";

export interface ProvisioningCategoryState {
  category: ModelCategory;
  status: CategoryLifecycleStatus;
  progressPercent: number | null;
  downloadedBytes: number | null;
  totalBytes: number | null;
  errorMessage: string | null;
}

export interface BootStatus {
  requiresProvisioning: boolean;
  bootPhase: BootPhase;
  categories: ProvisioningCategoryState[];
  activeSessionId: string | null;
}

export interface ProvisioningState {
  sessionId: string;
  bootPhase: BootPhase;
  categories: ProvisioningCategoryState[];
  canRetry: boolean;
}

export type ModelBundlePhase =
  | "idle"
  | "requesting_url"
  | "downloading"
  | "extracting"
  | "validating"
  | "success"
  | "error";

export interface InstallModelBundleRequest {
  apiKey: string;
  version: string;
  packageFilename?: string;
}

export interface InstalledModelBundleFolders {
  models: string;
  ttsModels: string;
  llmModels: string;
}

export interface InstallModelBundleResponse {
  correlationId: string;
  version: string;
  appDataDir: string;
  folders: InstalledModelBundleFolders;
  cleanupDeleted?: boolean | null;
}

export interface ModelBundleProgressEvent {
  phase: "download" | "extract";
  downloadedBytes?: number;
  totalBytes?: number;
  percent?: number;
  speedBps?: number;
  etaSeconds?: number;
  currentFile?: string;
  extractedCount?: number;
  totalCount?: number;
}

export interface ModelBundleErrorEvent {
  phase:
    | "requesting_url"
    | "downloading"
    | "extracting"
    | "validating"
    | "cleanup";
  errorCode: string;
  message: string;
  retryable?: boolean;
  correlationId?: string;
  details?: Record<string, unknown>;
}

export interface ModelBundleInstalledEvent {
  version: string;
  appDataDir: string;
  folders: InstalledModelBundleFolders;
}

export type ReportVersionStatus = "draft" | "final";

export type ReportVersionSourceType = "llm" | "manual" | "hybrid";

export interface ReportVersionSummary {
  id: string;
  historyEntryId: number;
  versionNumber: number;
  status: ReportVersionStatus;
  sourceType: ReportVersionSourceType;
  createdAt: number;
  manualModified: boolean;
}

export interface ReportVersion extends ReportVersionSummary {
  content: string;
  metadataJson?: string | null;
}

export type PassOnStatus = "queued" | "failed" | "cancelled" | "sent";

export interface ReportVersionsUpdatedEvent {
  historyEntryId: number;
}

export interface PassOnStatusUpdatedEvent {
  historyEntryId: number;
  status: PassOnStatus;
  finalVersionId?: string | null;
}

export interface CreateReportVersionResponse {
  versionId: string;
}

export interface SubmitPassOnResponse {
  status: PassOnStatus;
}

export type TtsProviderMode = "internal" | "external";

export interface ExternalTtsSettings {
  endpoint: string;
  voiceName: string | null;
  tokenApiKeyMasked: string | null;
}

export interface TtsProviderSettings {
  mode: TtsProviderMode;
  external: ExternalTtsSettings | null;
}
