find_package(PkgConfig REQUIRED)
pkg_check_modules(IBUS REQUIRED IMPORTED_TARGET ibus-1.0)

add_executable(test-ibus test-ibus.c)
target_link_libraries(test-ibus PRIVATE PkgConfig::IBUS)

find_program(IBUS_DAEMON ibus-daemon)
find_program(DBUS_RUN_SESSION dbus-run-session)
if(IBUS_DAEMON AND DBUS_RUN_SESSION)
  add_test(NAME ibus_typing
           COMMAND sh "${CMAKE_CURRENT_SOURCE_DIR}/run-test.sh"
                   "$<TARGET_FILE:ibus-engine-kolom>" "${CMAKE_CURRENT_BINARY_DIR}/kolom.xml"
                   "$<TARGET_FILE:test-ibus>")
endif()

add_executable(ibus-engine-kolom kolom-ibus.c)
target_link_libraries(ibus-engine-kolom PRIVATE PkgConfig::IBUS kolom_core)
install(TARGETS ibus-engine-kolom DESTINATION "${CMAKE_INSTALL_LIBEXECDIR}" COMPONENT ibus)

set(KOLOM_IBUS_EXEC "${CMAKE_INSTALL_FULL_LIBEXECDIR}/ibus-engine-kolom")
set(KOLOM_SETTINGS_EXEC "${CMAKE_INSTALL_FULL_BINDIR}/kolom-settings")
configure_file(kolom.xml.in kolom.xml @ONLY)
install(FILES "${CMAKE_CURRENT_BINARY_DIR}/kolom.xml" DESTINATION "${CMAKE_INSTALL_DATADIR}/ibus/component" COMPONENT ibus)
