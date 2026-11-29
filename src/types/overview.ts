import type { RepositorySummary } from "@/types/repository";

export type LanguageCount = {
  language: string;
  fileCount: number;
};

export type LargestFile = {
  relativePath: string;
  lineCount: number;
};

export type RepositoryOverview = {
  summary: RepositorySummary;
  linesOfCode: number;
  languageBreakdown: LanguageCount[];
  largestFiles: LargestFile[];
  internalDependencyCount: number;
  parseFailureCount: number;
};
