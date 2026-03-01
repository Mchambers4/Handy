import { useCallback } from "react";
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
  const listVersions = useCallback(async (historyEntryId: number) => {
    const response = await commands.listReportVersions(historyEntryId);
    if (response.status === "error") {
      throw new Error(response.error);
    }
    return (response.data ?? []) as ReportVersionSummary[];
  }, []);

  const getVersion = useCallback(async (versionId: string) => {
    const response = await commands.getReportVersion(versionId);
    if (response.status === "error") {
      throw new Error(response.error);
    }
    return response.data as ReportVersion;
  }, []);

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

      return response.data as CreateReportVersionResponse;
    },
    [],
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

      return response.data as CreateReportVersionResponse;
    },
    [],
  );

  const finalizeVersion = useCallback(async (versionId: string) => {
    const response = await commands.finalizeReportVersion(versionId);
    if (response.status === "error") {
      throw new Error(response.error);
    }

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
    submitPassOn,
  };
};
