import { fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import ModelBundleStep from "@/components/onboarding/ModelBundleStep";

describe("ModelBundleStep error actions", () => {
  const onRetry = vi.fn().mockResolvedValue(undefined);
  const onRedownload = vi.fn().mockResolvedValue(undefined);
  const onBackToKey = vi.fn();

  beforeEach(() => {
    onRetry.mockClear();
    onRedownload.mockClear();
    onBackToKey.mockClear();
  });

  it("renders back-to-key action for auth/requesting-url failures", () => {
    render(
      <ModelBundleStep
        phase="error"
        progress={null}
        error={{
          phase: "requesting_url",
          errorCode: "auth_invalid_key",
          message: "Key invalid or expired",
        }}
        onRetry={onRetry}
        onRedownload={onRedownload}
        showBackToKey
        onBackToKey={onBackToKey}
      />,
    );

    expect(
      screen.getByText("onboarding.modelBundle.errors.requestingUrl"),
    ).toBeInTheDocument();
    fireEvent.click(
      screen.getByRole("button", { name: "onboarding.modelBundle.backToKey" }),
    );
    expect(onBackToKey).toHaveBeenCalledTimes(1);
  });

  it("renders retry and redownload actions for downloading failures", () => {
    render(
      <ModelBundleStep
        phase="error"
        progress={null}
        error={{
          phase: "downloading",
          errorCode: "download_network_failure",
          message: "network timeout",
        }}
        onRetry={onRetry}
        onRedownload={onRedownload}
        onBackToKey={onBackToKey}
      />,
    );

    fireEvent.click(
      screen.getByRole("button", { name: "onboarding.modelBundle.retry" }),
    );
    fireEvent.click(
      screen.getByRole("button", { name: "onboarding.modelBundle.redownload" }),
    );

    expect(onRetry).toHaveBeenCalledTimes(1);
    expect(onRedownload).toHaveBeenCalledTimes(1);
  });

  it("renders extracting-specific message for extraction failures", () => {
    render(
      <ModelBundleStep
        phase="error"
        progress={null}
        error={{
          phase: "extracting",
          errorCode: "extract_invalid_archive",
          message: "Unsafe archive entry path",
        }}
        onRetry={onRetry}
        onRedownload={onRedownload}
        onBackToKey={onBackToKey}
      />,
    );

    expect(
      screen.getByText("onboarding.modelBundle.errors.extracting"),
    ).toBeInTheDocument();
  });
});
