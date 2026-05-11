import { create } from "zustand";
import type { ModelBundleErrorEvent, ModelBundlePhase } from "@/lib/types";

interface OnboardingStore {
  phase: ModelBundlePhase;
  correlationId: string | null;
  retryBudgetPerPhase: number;
  retryCounts: {
    downloading: number;
    extracting: number;
    validating: number;
  };
  lastError: ModelBundleErrorEvent | null;

  setPhase: (phase: ModelBundlePhase) => void;
  setCorrelationId: (correlationId: string | null) => void;
  incrementRetry: (phase: "downloading" | "extracting" | "validating") => void;
  canRetryPhase: (
    phase: "downloading" | "extracting" | "validating",
  ) => boolean;
  exhaustsRetryPhase: (
    phase: "downloading" | "extracting" | "validating",
  ) => boolean;
  retryCurrentPhaseOrFail: () => boolean;
  setError: (error: ModelBundleErrorEvent | null) => void;
  resetForRedownload: () => void;
}

const DEFAULT_RETRY_BUDGET = 3;

const retryPhaseFromState = (
  phase: ModelBundlePhase,
): "downloading" | "extracting" | "validating" | null => {
  if (phase === "downloading") return "downloading";
  if (phase === "extracting") return "extracting";
  if (phase === "validating") return "validating";
  return null;
};

export const useOnboardingStore = create<OnboardingStore>((set, get) => ({
  phase: "idle",
  correlationId: null,
  retryBudgetPerPhase: DEFAULT_RETRY_BUDGET,
  retryCounts: {
    downloading: 0,
    extracting: 0,
    validating: 0,
  },
  lastError: null,

  setPhase: (phase) => set({ phase }),
  setCorrelationId: (correlationId) => set({ correlationId }),
  incrementRetry: (phase) =>
    set((state) => ({
      retryCounts: {
        ...state.retryCounts,
        [phase]: state.retryCounts[phase] + 1,
      },
    })),
  canRetryPhase: (phase) => {
    const state = get();
    return state.retryCounts[phase] < state.retryBudgetPerPhase;
  },
  exhaustsRetryPhase: (phase) => {
    const state = get();
    return state.retryCounts[phase] >= state.retryBudgetPerPhase;
  },
  retryCurrentPhaseOrFail: () => {
    const state = get();
    const phase = retryPhaseFromState(state.phase);
    if (!phase) {
      return false;
    }

    if (state.retryCounts[phase] >= state.retryBudgetPerPhase) {
      set({ phase: "error" });
      return false;
    }

    set((current) => ({
      retryCounts: {
        ...current.retryCounts,
        [phase]: current.retryCounts[phase] + 1,
      },
      phase,
      lastError: null,
    }));

    return true;
  },
  setError: (lastError) => set({ lastError, phase: "error" }),
  resetForRedownload: () =>
    set({
      phase: "requesting_url",
      correlationId: null,
      lastError: null,
      retryCounts: {
        downloading: 0,
        extracting: 0,
        validating: 0,
      },
    }),
}));
