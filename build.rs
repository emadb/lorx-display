fn main() {
    // Load environment variables from .env file for compile-time configuration
    match dotenvy::dotenv() {
        Ok(_) => {
            // Tell cargo to rerun the build script if .env changes
            println!("cargo:rerun-if-changed=.env");
            
            // Read and export environment variables for env! macro
            if let Ok(ssid) = std::env::var("SSID") {
                println!("cargo:rustc-env=SSID={}", ssid);
            } else {
                eprintln!("Warning: SSID not found in .env");
            }
            
            if let Ok(password) = std::env::var("PASSWORD") {
                println!("cargo:rustc-env=PASSWORD={}", password);
            } else {
                eprintln!("Warning: PASSWORD not found in .env");
            }
            
            if let Ok(api_url) = std::env::var("API_URL") {
                println!("cargo:rustc-env=API_URL={}", api_url);
            } else {
                eprintln!("Warning: API_URL not found in .env");
            }
        }
        Err(e) => {
            eprintln!("Warning: Could not load .env file: {}", e);
            eprintln!("Make sure .env exists with SSID, PASSWORD, and API_URL defined");
        }
    }
    
    linker_be_nice();
    println!("cargo:rustc-link-arg=-Tdefmt.x");
    // make sure linkall.x is the last linker script (otherwise might cause problems with flip-link)
    println!("cargo:rustc-link-arg=-Tlinkall.x");
}

fn linker_be_nice() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 {
        let kind = &args[1];
        let what = &args[2];

        match kind.as_str() {
            "undefined-symbol" => match what.as_str() {
                what if what.starts_with("_defmt_") => {
                    eprintln!();
                    eprintln!(
                        "💡 `defmt` not found - make sure `defmt.x` is added as a linker script and you have included `use defmt_rtt as _;`"
                    );
                    eprintln!();
                }
                "_stack_start" => {
                    eprintln!();
                    eprintln!("💡 Is the linker script `linkall.x` missing?");
                    eprintln!();
                }
                what if what.starts_with("esp_rtos_") => {
                    eprintln!();
                    eprintln!(
                        "💡 `esp-radio` has no scheduler enabled. Make sure you have initialized `esp-rtos` or provided an external scheduler."
                    );
                    eprintln!();
                }
                "embedded_test_linker_file_not_added_to_rustflags" => {
                    eprintln!();
                    eprintln!(
                        "💡 `embedded-test` not found - make sure `embedded-test.x` is added as a linker script for tests"
                    );
                    eprintln!();
                }
                "free"
                | "malloc"
                | "calloc"
                | "get_free_internal_heap_size"
                | "malloc_internal"
                | "realloc_internal"
                | "calloc_internal"
                | "free_internal" => {
                    eprintln!();
                    eprintln!(
                        "💡 Did you forget the `esp-alloc` dependency or didn't enable the `compat` feature on it?"
                    );
                    eprintln!();
                }
                _ => (),
            },
            // we don't have anything helpful for "missing-lib" yet
            _ => {
                std::process::exit(1);
            }
        }

        std::process::exit(0);
    }

    println!(
        "cargo:rustc-link-arg=-Wl,--error-handling-script={}",
        std::env::current_exe().unwrap().display()
    );
}
