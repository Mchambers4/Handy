import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { LogsView } from "@/components/settings/debug/LogsView";

const mockUseDebugLogs = vi.fn();

vi.mock("@/hooks/useDebugLogs", () => ({
  useDebugLogs: () => mockUseDebugLogs(),
}));

vi.mock("react-i18next", () => ({
  useTranslation: () => ({
    t: (key: string) => key,
    i18n: { language: "en" },
  }),
}));

describe("LogsView grouping and filters", () => {
  it("renders grouped sessions and allows collapse toggle", () => {
    const now = Date.now();
    const toggleSessionCollapsed = vi.fn();

    mockUseDebugLogs.mockReturnValue({
      events: [{ id: "1" }, { id: "2" }],
      filteredEvents: [{ id: "1" }, { id: "2" }],
      groupedEvents: {
        "session-1": [
          {
            id: "1",
            ts: now,
            level: "info",
            stage: "ui",
            outcome: "started",
            tag: "feature.capture",
            source: null,
            message: "Started",
          },
        ],
      },
      availableSeverities: ["debug", "info", "warn", "error"],
      availableStages: ["ui", "audio"],
      availableOutcomes: ["started", "success"],
      availableTags: ["feature.capture"],
      selectedSeverities: [],
      selectedStages: [],
      selectedOutcomes: [],
      selectedTags: [],
      setSelectedSeverities: vi.fn(),
      setSelectedStages: vi.fn(),
      setSelectedOutcomes: vi.fn(),
      setSelectedTags: vi.fn(),
      resetFilters: vi.fn(),
      collapsedSessionIds: [],
      toggleSessionCollapsed,
      exportTelemetrySession: vi.fn(),
      isLoading: false,
      droppedCount: 0,
    });

    render(<LogsView />);

    expect(
      screen.getByText(/settings.logs.groups.session/i),
    ).toBeInTheDocument();

    fireEvent.click(
      screen.getByRole("button", { name: /settings.logs.groups.collapse/i }),
    );
    expect(toggleSessionCollapsed).toHaveBeenCalledWith("session-1");
  });
});
