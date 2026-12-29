//! `millpond:schema-generated`: fails naming each file of `src/events/`
//! that is not what weir's generator writes now from `stores/millpond/` of
//! the published schemas the devenv shell pins, and fails naming
//! `MILLPOND_PUBLISHED_SCHEMAS` where it is unset. It runs no test and
//! writes nothing, so the gate runs it.

#[path = "schema-generated/check.rs"]
mod check;

use std::process::ExitCode;

fn main() -> ExitCode {
    let generated = check::generated();
    let schema = match check::schema() {
        Ok(schema) => schema,
        Err(why) => {
            eprintln!("schema-generated: {why}");
            return ExitCode::FAILURE;
        }
    };
    match check::differences(&schema, &generated) {
        Ok(found) if found.is_empty() => {
            println!(
                "schema-generated: {} is what weir writes from {}",
                generated.display(),
                schema.display()
            );
            ExitCode::SUCCESS
        }
        Ok(found) => {
            for difference in found {
                eprintln!("schema-generated: {difference}");
            }
            eprintln!(
                "schema-generated: rewrite it with weir at the revision that Cargo.toml pins, `weir schema gen \"$MILLPOND_PUBLISHED_SCHEMAS/stores/millpond\" --rust crates/millpond/src/events`"
            );
            ExitCode::FAILURE
        }
        Err(why) => {
            eprintln!("schema-generated: {why}");
            ExitCode::FAILURE
        }
    }
}
