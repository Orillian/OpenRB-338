# The Audio Unit (AUv2) build of the plugins (task-366, docs/plugin.md section 15): clap-wrapper
# wraps the CLAP that `cargo build -p orb-plugin --features au` makes into one
# OpenRB-338.component with five AudioComponents (the instrument and the four effects). The CLAP
# is only a build step: it is embedded in the component (Contents/PlugIns/OpenRB-338.clap) and
# not shipped on its own (task-278).
#
# Run by `cargo xtask au` (xtask/src/main.rs), which stages the CLAP bundle and passes:
#   ORB_CLAP        the staged OpenRB-338.clap bundle, built for this machine (the build helper
#                   loads it); the xtask then embeds the target's
#   ORB_AU_VERSION  the bundle version, YYYY.M.D (the AU version integer is made from it)
#
# The three sources are pinned archives checked by SHA-256 (FetchContent), so a build is
# reproducible and fetches nothing else: clap-wrapper's own CPM downloads are not used (the SDK
# roots are given). A new version is a deliberate edit of the URL and its hash.
cmake_minimum_required(VERSION 3.21)

if (NOT DEFINED CMAKE_OSX_DEPLOYMENT_TARGET)
    # the xtask passes it (MACOSX_DEPLOYMENT_TARGET or 11.0, as the app)
    set(CMAKE_OSX_DEPLOYMENT_TARGET 11.0 CACHE STRING "Minimum macOS version")
endif ()

project(openrb338-au LANGUAGES C CXX OBJC OBJCXX)

if (NOT APPLE)
    message(FATAL_ERROR "the Audio Units are built on macOS only")
endif ()
if (NOT DEFINED ORB_CLAP OR NOT IS_DIRECTORY "${ORB_CLAP}")
    message(FATAL_ERROR "ORB_CLAP must name the staged OpenRB-338.clap bundle (cargo xtask au)")
endif ()
if (NOT DEFINED ORB_AU_VERSION)
    message(FATAL_ERROR "ORB_AU_VERSION must be given (cargo xtask au)")
endif ()

set(CMAKE_CXX_STANDARD 17)

include(FetchContent)
FetchContent_Declare(clap_wrapper
    URL https://github.com/free-audio/clap-wrapper/archive/refs/tags/v0.18.0.tar.gz
    URL_HASH SHA256=24bae598b519129869c530f8e3222e0cc8363382379da0716d3c3b81a3f74216
    DOWNLOAD_EXTRACT_TIMESTAMP FALSE
    SOURCE_SUBDIR no-cmake)
# the CLAP SDK and the AudioUnitSDK at the versions clap-wrapper 0.18.0 itself would fetch
FetchContent_Declare(clap_sdk
    URL https://github.com/free-audio/clap/archive/refs/tags/1.2.10.tar.gz
    URL_HASH SHA256=58fdb977c6678859c15d57942378b651399178f49a3a8ecad1813b9f231dc096
    DOWNLOAD_EXTRACT_TIMESTAMP FALSE
    SOURCE_SUBDIR no-cmake)
FetchContent_Declare(audiounit_sdk
    URL https://github.com/apple/AudioUnitSDK/archive/refs/tags/AudioUnitSDK-1.1.0.tar.gz
    URL_HASH SHA256=32ab1f612f53c5c97148c83cb4efe4b303c51940e7aedb34f50a14745c87535f
    DOWNLOAD_EXTRACT_TIMESTAMP FALSE
    SOURCE_SUBDIR no-cmake)
# populated only: SOURCE_SUBDIR names a folder none of them has, so FetchContent adds no
# CMakeLists of theirs (clap-wrapper is added below, outside the default target; it adds the
# CLAP SDK itself)
FetchContent_MakeAvailable(clap_wrapper clap_sdk audiounit_sdk)

set(CLAP_SDK_ROOT "${clap_sdk_SOURCE_DIR}" CACHE PATH "" FORCE)
set(AUDIOUNIT_SDK_ROOT "${audiounit_sdk_SOURCE_DIR}" CACHE PATH "" FORCE)
set(CLAP_WRAPPER_DOWNLOAD_DEPENDENCIES OFF CACHE BOOL "" FORCE)
set(CLAP_WRAPPER_BUILD_AUV2 ON CACHE BOOL "" FORCE)
add_subdirectory("${clap_wrapper_SOURCE_DIR}" clap-wrapper EXCLUDE_FROM_ALL)

# The component. The manufacturer is given here too (the build helper's arguments); the type
# and subtype of each plugin come from the CLAP's clap.plugin-factory-info-as-auv2.draft0
# factory (src/au.rs, AU_PLUGINS), which the build helper reads from ORB_CLAP.
add_library(openrb338_auv2 MODULE)
target_add_auv2_wrapper(
    TARGET openrb338_auv2
    OUTPUT_NAME "OpenRB-338"
    BUNDLE_IDENTIFIER "net.emphased.openrb338.plugin"
    BUNDLE_VERSION "${ORB_AU_VERSION}"
    MANUFACTURER_NAME "OpenRB-338"
    MANUFACTURER_CODE "OpRb"
    MACOS_EMBEDDED_CLAP_LOCATION "${ORB_CLAP}"
)
