cmake_minimum_required(VERSION 3.5.0)
project(materialcraft_native)
set(CMAKE_CXX_STANDARD 17)
get_filename_component(MATERIALCRAFT_ROOT "${CMAKE_CURRENT_SOURCE_DIR}/../../../.." ABSOLUTE)

# OHOS_ARCH is the ABI hvigor is building (abiFilters in entry/build-profile.json5).
if(OHOS_ARCH STREQUAL "arm64-v8a")
  set(RUST_TARGET aarch64-unknown-linux-ohos)
elseif(OHOS_ARCH STREQUAL "x86_64")
  set(RUST_TARGET x86_64-unknown-linux-ohos)
elseif(OHOS_ARCH STREQUAL "armeabi-v7a")
  set(RUST_TARGET armv7-unknown-linux-ohos)
else()
  message(FATAL_ERROR "MaterialCraft does not support OHOS_ARCH=${OHOS_ARCH}")
endif()

if(NOT DEFINED MATERIALCRAFT_RUST_PROFILE)
  set(MATERIALCRAFT_RUST_PROFILE release)
endif()

if(DEFINED MATERIALCRAFT_RUST_TARGET_DIR AND NOT MATERIALCRAFT_RUST_TARGET_DIR STREQUAL "")
  set(RUST_LIBRARY "${MATERIALCRAFT_RUST_TARGET_DIR}/${RUST_TARGET}/${MATERIALCRAFT_RUST_PROFILE}/libmaterialcraft_hmos.a")
else()
  set(RUST_LIBRARY "${MATERIALCRAFT_ROOT}/native/rust/target/${RUST_TARGET}/${MATERIALCRAFT_RUST_PROFILE}/libmaterialcraft_hmos.a")
endif()

if(NOT EXISTS "${RUST_LIBRARY}")
  message(FATAL_ERROR "Run scripts/build_native.sh before building HAP: ${RUST_LIBRARY}")
endif()

add_library(materialcraft SHARED bridge.cpp)
target_link_libraries(materialcraft PRIVATE "${RUST_LIBRARY}" ace_napi.z ace_ndk.z native_buffer native_window native_vsync hilog_ndk.z EGL GLESv3 dl m pthread)
target_link_options(materialcraft PRIVATE "-Wl,--gc-sections" "-Wl,--exclude-libs,ALL")
