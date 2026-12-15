cmake_minimum_required(VERSION 3.20)
project(kolom VERSION 0.1.2 LANGUAGES C CXX)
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

# Each bridge is built when its development files are found; packagers pass
# -DENABLE_FCITX5=ON / -DENABLE_IBUS=ON so a missing one fails the build.
find_package(Fcitx5Core QUIET)
option(ENABLE_FCITX5 "Build the fcitx5 add-on" ${Fcitx5Core_FOUND})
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

# Licences: Kolom's, and every crate built into it (tools/third-party-licenses.py).
install(FILES LICENSE README.md packaging/THIRD-PARTY-LICENSES.txt DESTINATION "${CMAKE_INSTALL_DOCDIR}" COMPONENT kolom)
install(FILES packaging/debian-copyright RENAME copyright DESTINATION "${CMAKE_INSTALL_DOCDIR}" COMPONENT kolom)
find_program(PYTHON3 python3)
if(PYTHON3)
  add_test(NAME third_party_licenses_current
           COMMAND "${PYTHON3}" tools/third-party-licenses.py --check
           WORKING_DIRECTORY "${CMAKE_SOURCE_DIR}")
  set_tests_properties(third_party_licenses_current PROPERTIES SKIP_RETURN_CODE 77)
endif()

install(FILES data/kolom-settings.desktop DESTINATION "${CMAKE_INSTALL_DATADIR}/applications" COMPONENT kolom)
install(FILES data/kolom.svg DESTINATION "${CMAKE_INSTALL_DATADIR}/icons/hicolor/scalable/apps" COMPONENT kolom)

add_test(NAME install_layout
         COMMAND sh "${CMAKE_SOURCE_DIR}/tests/install-layout.sh" "${CMAKE_BINARY_DIR}"
                 "$<IF:$<BOOL:${ENABLE_FCITX5}>,ON,OFF>" "$<IF:$<BOOL:${ENABLE_IBUS}>,ON,OFF>"
                 "$<IF:$<BOOL:${ENABLE_SETTINGS}>,ON,OFF>")

# Packages: one per install component, the bridges depend on kolom.
set(CPACK_PACKAGE_NAME kolom)
set(CPACK_PACKAGE_VERSION "${PROJECT_VERSION}")
set(CPACK_PACKAGE_CONTACT "Kolom <kolom@users.noreply.github.com>")
set(CPACK_PACKAGE_DESCRIPTION_SUMMARY "Bangla phonetic keyboard")
set(CPACK_RESOURCE_FILE_LICENSE "${CMAKE_SOURCE_DIR}/LICENSE")
set(CPACK_PACKAGING_INSTALL_PREFIX /usr)
set(CPACK_COMPONENTS_GROUPING IGNORE)
set(CPACK_DEB_COMPONENT_INSTALL ON)
set(CPACK_RPM_COMPONENT_INSTALL ON)

set(CPACK_DEBIAN_FILE_NAME DEB-DEFAULT)
set(CPACK_DEBIAN_PACKAGE_SHLIBDEPS ON)
set(CPACK_DEBIAN_PACKAGE_SECTION utils)
set(CPACK_DEBIAN_KOLOM_PACKAGE_NAME kolom)
set(CPACK_DEBIAN_KOLOM_PACKAGE_DEPENDS
    "qml6-module-qtquick, qml6-module-qtquick-controls, qml6-module-qtquick-layouts, qml6-module-qtquick-window, qml6-module-qtquick-templates, qml6-module-qtqml-workerscript")
set(CPACK_DEBIAN_KOLOM_PACKAGE_RECOMMENDS "fonts-noto-core")
set(CPACK_DEBIAN_FCITX5_PACKAGE_NAME fcitx5-kolom)
set(CPACK_DEBIAN_FCITX5_PACKAGE_DEPENDS "kolom (= ${PROJECT_VERSION}), fcitx5")
set(CPACK_DEBIAN_IBUS_PACKAGE_NAME ibus-kolom)
set(CPACK_DEBIAN_IBUS_PACKAGE_DEPENDS "kolom (= ${PROJECT_VERSION}), ibus")

set(CPACK_RPM_FILE_NAME RPM-DEFAULT)
set(CPACK_RPM_PACKAGE_LICENSE "GPL-3.0-or-later AND MPL-2.0")
set(CPACK_RPM_KOLOM_PACKAGE_NAME kolom)
# The compiled QML uses Qt's private API: ask for the exact Qt it was built
# with, as Fedora's own Qt packages do (Debian's tools add this by themselves).
execute_process(COMMAND rpm -q --qf "%{VERSION}" qt6-qtdeclarative
                OUTPUT_VARIABLE KOLOM_QT_DECL_VERSION RESULT_VARIABLE KOLOM_RPM_QUERY ERROR_QUIET)
if(KOLOM_RPM_QUERY EQUAL 0)
  set(CPACK_RPM_KOLOM_PACKAGE_REQUIRES "qt6-qtdeclarative = ${KOLOM_QT_DECL_VERSION}")
else()
  set(CPACK_RPM_KOLOM_PACKAGE_REQUIRES "qt6-qtdeclarative")
endif()
set(CPACK_RPM_KOLOM_PACKAGE_SUGGESTS "google-noto-serif-bengali-fonts")
set(CPACK_RPM_FCITX5_PACKAGE_NAME fcitx5-kolom)
set(CPACK_RPM_FCITX5_PACKAGE_REQUIRES "kolom = ${PROJECT_VERSION}, fcitx5")
set(CPACK_RPM_IBUS_PACKAGE_NAME ibus-kolom)
set(CPACK_RPM_IBUS_PACKAGE_REQUIRES "kolom = ${PROJECT_VERSION}, ibus")
set(CPACK_RPM_EXCLUDE_FROM_AUTO_FILELIST_ADDITION
    /usr/share/applications /usr/share/icons /usr/share/icons/hicolor /usr/share/icons/hicolor/scalable
    /usr/share/icons/hicolor/scalable/apps /usr/share/fcitx5 /usr/share/fcitx5/addon
    /usr/share/fcitx5/inputmethod /usr/lib64/fcitx5 /usr/share/ibus /usr/share/ibus/component /usr/libexec)
include(CPack)
