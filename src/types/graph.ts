export type GraphNode = {
  id: string;
  label: string;
  path: string;
  language: string;
  fanIn: number;
  fanOut: number;
};

export type GraphEdge = {
  id: string;
  source: string;
  target: string;
  kind: string;
};

export type GraphData = {
  nodes: GraphNode[];
  edges: GraphEdge[];
};
