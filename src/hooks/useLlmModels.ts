import { useCallback } from "react";
import { commands } from "@/bindings";

export const useLlmModels = () => {
  const fetchModels = useCallback(async () => {
    return commands.getAvailableLlmModels();
  }, []);

  const fetchCurrentModel = useCallback(async () => {
    return commands.getCurrentLlmModel();
  }, []);

  const setActiveModel = useCallback(async (modelId: string) => {
    return commands.setActiveLlmModel(modelId);
  }, []);

  const downloadModel = useCallback(async (modelId: string) => {
    return commands.downloadLlmModel(modelId);
  }, []);

  const deleteModel = useCallback(async (modelId: string) => {
    return commands.deleteLlmModel(modelId);
  }, []);

  return {
    fetchModels,
    fetchCurrentModel,
    setActiveModel,
    downloadModel,
    deleteModel,
  };
};
