import { cn } from "@/lib/utils";

export function AnimatedShinyText({
  children,
  className,
}: {
  children: React.ReactNode;
  className?: string;
}) {
  return (
    <span
      style={{ "--shiny-width": "120px" } as React.CSSProperties}
      className={cn(
        "inline-flex animate-shiny-text items-center gap-1.5 bg-clip-text text-transparent",
        "bg-[linear-gradient(110deg,#a1a1aa_35%,#ffffff_50%,#a1a1aa_65%)] bg-[length:220%_100%]",
        className
      )}
    >
      {children}
    </span>
  );
}
