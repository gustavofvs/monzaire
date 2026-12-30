import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/lib/utils";

const badgeVariants = cva(
  "inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-[11px] font-medium tracking-tight transition-colors",
  {
    variants: {
      variant: {
        default: "border-white/[0.1] bg-white/[0.06] text-zinc-200",
        blue: "border-[#0A84FF]/30 bg-[#0A84FF]/15 text-[#64B5FF]",
        green: "border-[#30D158]/30 bg-[#30D158]/15 text-[#5EE27E]",
        volt: "border-[#CCFF00]/30 bg-[#CCFF00]/12 text-[#D9FF40]",
        amber: "border-amber-400/30 bg-amber-400/12 text-amber-300",
      },
    },
    defaultVariants: {
      variant: "default",
    },
  }
);

export interface BadgeProps
  extends React.HTMLAttributes<HTMLSpanElement>,
    VariantProps<typeof badgeVariants> {}

export function Badge({ className, variant, ...props }: BadgeProps) {
  return <span className={cn(badgeVariants({ variant }), className)} {...props} />;
}
