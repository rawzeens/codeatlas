#[derive(Debug, Clone, Copy)]
pub struct RuleMeta {
    pub id: &'static str,
    pub title: &'static str,
}

pub const CIRCULAR_DEPENDENCY: RuleMeta = RuleMeta {
    id: "circular-dependency",
    title: "Circular dependency",
};

pub const HIGH_FAN_IN: RuleMeta = RuleMeta {
    id: "high-fan-in",
    title: "High fan-in",
};

pub const HIGH_FAN_OUT: RuleMeta = RuleMeta {
    id: "high-fan-out",
    title: "High fan-out",
};

pub const POTENTIALLY_UNUSED: RuleMeta = RuleMeta {
    id: "potentially-unused",
    title: "Potentially unused file",
};
