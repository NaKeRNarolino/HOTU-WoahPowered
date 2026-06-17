mod health_vial;

use woah::core::utilities::HoldBuilder;
use std::path::PathBuf;
use woah::bedrock::metadata::{BedrockSpecificMetadata, ScriptModule, ScriptModuleName};
use woah::core::{PackImplementation, PackProcessingEvents, Woah};
use woah::core::metadata::{AdditionalMetadata, PackMetadata};
use woah::woah;
use crate::health_vial::HealthVial;

struct Pack;

impl PackImplementation for Pack {
    fn initialize(&self, events: &PackProcessingEvents) {
        events.item_registration.subscribe(|reg| {
            for item in HealthVial::items() {
                reg.register_item(item)
            }
        })
    }

    fn metadata(&self) -> PackMetadata {
        use ScriptModuleName::*;
        woah! {
            @PackMetadata {
                name = "Heart of the Universe (EWP)";
                description = "Experimental Woah powered version of the \"Heart of the Universe\" pack";
                author = "NaKeR";
                version = (0, 3, 0);
                additional = @AdditionalMetadata {
                    bedrock_specific = @BedrockSpecificMetadata {
                        min_engine_version = (1, 26, 0);
                        script_modules = vec![
                            @ScriptModule {
                                name = Server;
                                version = "beta";
                            },
                            @ScriptModule {
                                name = Ui;
                                version = "beta";
                            }
                        ]
                    }
                }
            }
        }
    }

    fn build_path(&self) -> PathBuf {
        PathBuf::from("./build/dbg/")
    }
}

fn main() {
    Woah::pack(Pack);
}
