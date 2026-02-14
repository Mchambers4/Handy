import type { ProvisioningCategoryState } from "@/lib/types";

interface ProvisioningProgressProps {
  categories: ProvisioningCategoryState[];
}

const ProvisioningProgress: React.FC<ProvisioningProgressProps> = ({
  categories,
}) => {
  const total = categories.length;
  const ready = categories.filter((category) => category.status === "ready").length;
  const percent = total > 0 ? Math.round((ready / total) * 100) : 0;

  return (
    <div className="w-full p-3 rounded-lg bg-white/5 border border-mid-gray/20">
      <div className="flex items-center justify-between text-sm text-text/80">
        <span>{ready}/{total}</span>
        <span>{percent}%</span>
      </div>
      <div className="mt-2 h-2 w-full rounded bg-white/10 overflow-hidden">
        <div
          className="h-full bg-logo-primary transition-all"
          style={{ width: `${Math.min(100, Math.max(0, percent))}%` }}
        />
      </div>
    </div>
  );
};

export default ProvisioningProgress;
