import { useEffect } from "react";
import { useQaInboxStore } from "@/stores/qaInboxStore";

export const useQaInbox = () => {
  const threads = useQaInboxStore((state) => state.threads);
  const isLoading = useQaInboxStore((state) => state.isLoading);
  const error = useQaInboxStore((state) => state.error);
  const initialize = useQaInboxStore((state) => state.initialize);

  useEffect(() => {
    void initialize();
  }, [initialize]);

  return {
    threads,
    isLoading,
    error,
  };
};
