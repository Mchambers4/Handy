import { commands, type StartProvisioningResponse } from "@/bindings";
import type { BootStatus, ProvisioningState } from "@/lib/types";

const unwrap = <T>(
  result: { status: "ok"; data: T } | { status: "error"; error: string },
): T => {
  if (result.status === "error") {
    throw new Error(result.error);
  }
  return result.data;
};

export const modelBootClient = {
  async getStatus(): Promise<BootStatus> {
    return unwrap(await commands.modelBootStatus());
  },

  async getProvisioningState(): Promise<ProvisioningState> {
    return unwrap(await commands.getModelProvisioningState());
  },

  async startProvisioning(): Promise<StartProvisioningResponse> {
    return unwrap(await commands.startModelProvisioning());
  },

  async retryFailedProvisioning(): Promise<StartProvisioningResponse> {
    return unwrap(await commands.retryFailedModelProvisioning());
  },
};
