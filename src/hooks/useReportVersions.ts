import { useCallback, useRef } from "react";
import { commands } from "@/bindings";
import type {
  CreateReportVersionResponse,
  PassOnStatus,
  ReportVersion,
  ReportVersionSourceType,
  ReportVersionSummary,
} from "@/bindings";

interface CreateReportVersionFromLlmRequest {
  historyEntryId: number;
  content: string;
  sourceType?: ReportVersionSourceType;
  metadataJson?: string | null;
}

interface CreateReportVersionFromManualRequest {
  historyEntryId: number;
  content: string;
  metadataJson?: string | null;
}

interface SubmitPassOnRequest {
  historyEntryId: number;
  finalVersionId: string;
}

export const useReportVersions = () => {
  const versionsCacheRef = useRef(new Map<number, ReportVersionSummary[]>());
  const versionByIdCacheRef = useRef(new Map<string, ReportVersion>());

  const invalidateHistoryCache = useCallback((historyEntryId: number) => {
    versionsCacheRef.current.delete(historyEntryId);
  }, []);

  const cacheVersions = useCallback(
    (historyEntryId: number, versions: ReportVersionSummary[]) => {
      versionsCacheRef.current.set(historyEntryId, versions);
    },
    [],
  );

  const cacheVersion = useCallback((version: ReportVersion) => {
    versionByIdCacheRef.current.set(version.id, version);
  }, []);

  const listVersions = useCallback(
    async (historyEntryId: number) => {
      const response = await commands.listReportVersions(historyEntryId);
      if (response.status === "error") {
        throw new Error(response.error);
      }

      const versions = (response.data ?? []) as ReportVersionSummary[];
      cacheVersions(historyEntryId, versions);
      return versions;
    },
    [cacheVersions],
  );

  const getVersion = useCallback(
    async (versionId: string) => {
      const cached = versionByIdCacheRef.current.get(versionId);
      if (cached) {
        return cached;
      }

      const response = await commands.getReportVersion(versionId);
      if (response.status === "error") {
        throw new Error(response.error);
      }

      const version = response.data as ReportVersion;
      cacheVersion(version);
      return version;
    },
    [cacheVersion],
  );

  const refreshHistoryVersions = useCallback(
    async (historyEntryId: number, preferredVersionId?: string) => {
      const versions = await listVersions(historyEntryId);
      const versionId = preferredVersionId ?? versions[0]?.id;
      if (!versionId) {
        return { versions, selectedVersion: null as ReportVersion | null };
      }

      const selectedVersion = await getVersion(versionId);
      return { versions, selectedVersion };
    },
    [getVersion, listVersions],
  );

  const createFromLlm = useCallback(
    async (request: CreateReportVersionFromLlmRequest) => {
      const response = await commands.createReportVersionFromLlm({
        history_entry_id: request.historyEntryId,
        content: request.content,
        source_type: request.sourceType ?? "llm",
        metadata_json: request.metadataJson ?? null,
      });

      if (response.status === "error") {
        throw new Error(response.error);
      }

      invalidateHistoryCache(request.historyEntryId);
      return response.data as CreateReportVersionResponse;
    },
    [invalidateHistoryCache],
  );

  const createFromManual = useCallback(
    async (request: CreateReportVersionFromManualRequest) => {
      const response = await commands.createReportVersionFromManual({
        history_entry_id: request.historyEntryId,
        content: request.content,
        metadata_json: request.metadataJson ?? null,
      });

      if (response.status === "error") {
        throw new Error(response.error);
      }

      invalidateHistoryCache(request.historyEntryId);
      return response.data as CreateReportVersionResponse;
    },
    [invalidateHistoryCache],
  );

  const finalizeVersion = useCallback(async (versionId: string) => {
    const response = await commands.finalizeReportVersion(versionId);
    if (response.status === "error") {
      throw new Error(response.error);
    }

    versionByIdCacheRef.current.delete(versionId);
    versionsCacheRef.current.clear();
    return response.data as CreateReportVersionResponse;
  }, []);

  const submitPassOn = useCallback(async (request: SubmitPassOnRequest) => {
    const response = await commands.submitPassOn({
      history_entry_id: request.historyEntryId,
      final_version_id: request.finalVersionId,
    });

    if (response.status === "error") {
      throw new Error(response.error);
    }

    return (response.data?.status ?? "queued") as PassOnStatus;
  }, []);

  return {
    listVersions,
    getVersion,
    createFromLlm,
    createFromManual,
    finalizeVersion,
    refreshHistoryVersions,
    invalidateHistoryCache,
    submitPassOn,
  };
};
