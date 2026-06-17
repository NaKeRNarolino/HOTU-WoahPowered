use woah::core::utilities::{HoldBuilder, Identifier};
use woah::eo::sjson;
use woah::eo;
use woah::eo::sjson::ToSJson;
use woah::item::components::v1_26_10::DisplayName;
use woah::item::Item;
use woah::woah;

pub struct HealthVial;

impl HealthVial {
    pub fn items() -> Vec<Item> {
        let mut v = vec![];
        for i in 0..3 {
            let icon = format!("naker_hotu_health_vial_{}", i);
            v.push(woah! {
                @Item {
                    id = Identifier::new("naker_hotu", format!("health_vial_{}", i));
                    components = sjson! {
                        minecraft:display_name {
                            value = "Health Vial"
                        },
                        minecraft:icon {
                            value = $icon
                        }
                    }
                }
            })
        }
        v
    }
}