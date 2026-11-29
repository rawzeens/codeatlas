export type AppInfo = {
  name: string;
  version: string;
  offline: boolean;
};

export type DatabaseStatus = {
  path: string;
  migrationVersion: number;
  repositoryCount: number;
};

export type AppError = {
  code: string;
  message: string;
  recoverable: boolean;
  suggestedAction?: string;
};

export type ThemeMode = "light" | "dark" | "system";
