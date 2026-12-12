find_package(Fcitx5Core REQUIRED)
include("${FCITX_INSTALL_CMAKECONFIG_DIR}/Fcitx5Utils/Fcitx5CompilerSettings.cmake")

add_library(kolom MODULE kolom.cpp)
target_link_libraries(kolom PRIVATE Fcitx5::Core kolom_core)
# Keep riti's and Rust's symbols inside this add-on so they cannot clash with
# another Rust add-on (such as OpenBangla's) loaded in the same fcitx5.
target_link_options(kolom PRIVATE "LINKER:--exclude-libs,ALL")
set_target_properties(kolom PROPERTIES PREFIX "")

install(TARGETS kolom DESTINATION "${FCITX_INSTALL_LIBDIR}/fcitx5" COMPONENT fcitx5)
install(FILES kolom-addon.conf RENAME kolom.conf DESTINATION "${FCITX_INSTALL_PKGDATADIR}/addon" COMPONENT fcitx5)
install(FILES kolom-im.conf RENAME kolom.conf DESTINATION "${FCITX_INSTALL_PKGDATADIR}/inputmethod" COMPONENT fcitx5)
