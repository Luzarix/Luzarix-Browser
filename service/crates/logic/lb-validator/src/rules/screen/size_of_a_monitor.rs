//! `screen.size_of_a_monitor` (warning): the only screen of a desktop is one that is sold as a monitor, not a panel of
//! laptops and tablets.

use lb_catalog::records::screens::is_of_size;
use lb_profile_schema::validation::{Finding, Level, Rule};

use crate::context::{Context, describe, finding};
use crate::rules::Check;

/// The rule.
#[derive(Debug)]
pub struct This;

impl Check for This {
    fn rule(&self) -> Rule {
        describe(
            "screen.size_of_a_monitor",
            Level::Warning,
            &["device.screens", "device.os.name"],
        )
    }

    fn check(&self, context: &Context<'_>) -> Vec<Finding> {
        let device = &context.profile.device;
        let sets = context.catalog.screens.iter();
        let mut panels = sets
            .filter(|set| set.os == device.os.name)
            .filter_map(|set| set.built_in.as_ref())
            .flat_map(|built_in| &built_in.sizes);
        let [screen] = device.screens.as_slice() else {
            return Vec::new();
        };
        let same = |size: &&[u32; 2]| is_of_size(screen.width, screen.height, screen.dpr, **size);
        match panels.find(same) {
            Some([width, height]) if !screen.internal => vec![finding(
                &self.rule(),
                "device.screens[0]",
                &[("width", width.to_string()), ("height", height.to_string())],
            )],
            _ => Vec::new(),
        }
    }
}
