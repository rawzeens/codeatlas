import { useEffect, type ReactNode } from "react";
import { subscribeSystemTheme, useThemeStore } from "@/stores/theme";

type ProvidersProps = {
  children: ReactNode;
};

export function Providers({ children }: ProvidersProps) {
  const hydrate = useThemeStore((state) => state.hydrate);

  useEffect(() => {
    hydrate();
    return subscribeSystemTheme();
  }, [hydrate]);

  return children;
}
