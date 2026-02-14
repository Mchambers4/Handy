import { render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import InboxView from "@/components/inbox/InboxView";

vi.mock("@/hooks/useQaInbox", () => ({
  useQaInbox: () => ({
    threads: [
      {
        thread_id: "thread-1",
        title: "Thread One",
        status: "needs_answer",
        current_question: "First question",
      },
      {
        thread_id: "thread-2",
        title: "Thread Two",
        status: "ready",
        current_question: "Second question",
      },
    ],
    isLoading: false,
    error: null,
  }),
}));

vi.mock("@/components/inbox/InboxDetail", () => ({
  default: ({ threadId }: { threadId: string }) => (
    <div data-testid="inbox-detail">{threadId}</div>
  ),
}));

describe("InboxView TTS non-visual regression", () => {
  it("keeps selection and visual state unchanged when TTS lifecycle events fire", async () => {
    const { container } = render(<InboxView />);

    await waitFor(() => {
      expect(screen.getByTestId("inbox-detail")).toHaveTextContent("thread-1");
    });

    const selectedBefore = container.querySelector("button.bg-logo-primary\\/20");
    expect(selectedBefore).not.toBeNull();

    window.dispatchEvent(
      new CustomEvent("tts-speaking-started", {
        detail: { threadId: "thread-1", playbackAttemptId: "attempt-1" },
      }),
    );
    window.dispatchEvent(
      new CustomEvent("tts-speaking-finished", {
        detail: { threadId: "thread-1", playbackAttemptId: "attempt-1" },
      }),
    );
    window.dispatchEvent(
      new CustomEvent("tts-error", {
        detail: { threadId: "thread-1", message: "simulated" },
      }),
    );

    await waitFor(() => {
      expect(screen.getByTestId("inbox-detail")).toHaveTextContent("thread-1");
    });

    const selectedAfter = container.querySelector("button.bg-logo-primary\\/20");
    expect(selectedAfter).not.toBeNull();
    expect(selectedAfter).toBe(selectedBefore);
  });
});
