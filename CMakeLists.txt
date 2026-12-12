cmake_minimum_required(VERSION 3.20)
project(kolom VERSION 0.1.0 LANGUAGES C CXX)
include(GNUInstallDirs)

# kolom-core is built by Cargo and used here as a static library.
# Cargo builds into this build folder, so builds for other systems (containers)
# and $CARGO_TARGET_DIR never mix up their libraries.
set(KOLOM_CARGO_DIR "${CMAKE_BINARY_DIR}/cargo")
set(KOLOM_CORE_LIB "${KOLOM_CARGO_DIR}/release/libkolom_core.a")
add_custom_target(kolom_core_build ALL
  COMMAND cargo build --release -p kolom-core --target-dir "${KOLOM_CARGO_DIR}"
  WORKING_DIRECTORY "${CMAKE_SOURCE_DIR}"
  BYPRODUCTS "${KOLOM_CORE_LIB}"
  USES_TERMINAL)
add_library(kolom_core STATIC IMPORTED GLOBAL)
set_target_properties(kolom_core PROPERTIES
  IMPORTED_LOCATION "${KOLOM_CORE_LIB}"
  INTERFACE_INCLUDE_DIRECTORIES "${CMAKE_SOURCE_DIR}/crates/kolom-core/include"
  INTERFACE_LINK_LIBRARIES "gcc_s;util;rt;pthread;m;dl")
add_dependencies(kolom_core kolom_core_build)

enable_testing()
add_executable(c_api_smoke crates/kolom-core/tests/c_api_smoke.c)
target_link_libraries(c_api_smoke PRIVATE kolom_core)
add_test(NAME c_api_smoke COMMAND c_api_smoke)

option(ENABLE_SETTINGS "Build the Kolom settings app" ON)
if(ENABLE_SETTINGS)
  set(KOLOM_SETTINGS_BIN "${KOLOM_CARGO_DIR}/release/kolom-settings")
  add_custom_target(kolom_settings_build ALL
    COMMAND cargo build --release -p kolom-settings --target-dir "${KOLOM_CARGO_DIR}"
    WORKING_DIRECTORY "${CMAKE_SOURCE_DIR}"
    BYPRODUCTS "${KOLOM_SETTINGS_BIN}"
    USES_TERMINAL)
  install(PROGRAMS "${KOLOM_SETTINGS_BIN}" DESTINATION "${CMAKE_INSTALL_BINDIR}" COMPONENT kolom)
endif()

option(ENABLE_FCITX5 "Build the fcitx5 add-on" ON)
if(ENABLE_FCITX5)
  add_subdirectory(bridges/fcitx5)
endif()

find_package(PkgConfig QUIET)
if(PkgConfig_FOUND)
  pkg_check_modules(IBUS_PROBE QUIET ibus-1.0)
endif()
option(ENABLE_IBUS "Build the ibus engine" ${IBUS_PROBE_FOUND})
if(ENABLE_IBUS)
  add_subdirectory(bridges/ibus)
endif()

install(FILES data/kolom-settings.desktop DESTINATION "${CMAKE_INSTALL_DATADIR}/applications" COMPONENT kolom)
install(FILES data/kolom.svg DESTINATION "${CMAKE_INSTALL_DATADIR}/icons/hicolor/scalable/apps" COMPONENT kolom)

add_test(NAME install_layout
         COMMAND sh "${CMAKE_SOURCE_DIR}/tests/install-layout.sh" "${CMAKE_BINARY_DIR}"
                 "$<IF:$<BOOL:${ENABLE_FCITX5}>,ON,OFF>" "$<IF:$<BOOL:${ENABLE_IBUS}>,ON,OFF>")
