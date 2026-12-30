import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/lib/utils";

const buttonVariants = cva(
  "inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-xl text-sm font-medium transition-all duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[#0A84FF]/60 disabled:pointer-events-none disabled:opacity-45 active:scale-[0.98] cursor-pointer",
  {
    variants: {
      variant: {
        default: "bg-[#0A84FF] text-white shadow-[0_1px_0_rgba(255,255,255,0.2)_inset,0_8px_24px_rgba(10,132,255,0.3)] hover:bg-[#1e8fff]",
        secondary: "bg-white/[0.07] text-zinc-100 border border-white/[0.1] hover:bg-white/[0.12] hover:border-white/[0.16]",
        ghost: "text-zinc-400 hover:bg-white/[0.06] hover:text-zinc-100",
        destructive: "bg-red-500/15 text-red-400 border border-red-500/25 hover:bg-red-500/25",
      },
      size: {
        default: "h-10 px-4 py-2",
        sm: "h-8 rounded-lg px-3 text-xs",
        lg: "h-11 rounded-xl px-6 text-sm font-semibold",
        icon: "h-9 w-9 rounded-lg",
      },
    },
    defaultVariants: {
      variant: "default",
      size: "default",
    },
  }
);

export interface ButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement>,
    VariantProps<typeof buttonVariants> {}

export const Button = React.forwardRef<HTMLButtonElement, ButtonProps>(
  ({ className, variant, size, ...props }, ref) => (
    <button ref={ref} className={cn(buttonVariants({ variant, size, className }))} {...props} />
  )
);
Button.displayName = "Button";
