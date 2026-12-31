# What reads the card. FatFs is the one of the ESP-IDF that builds, with settings of our own: ESP-IDF has none for exFAT and
# for reading only. ff.h asks for a ffconf.h beside it, so its files are copied there. A FatFs of another revision than
# ffconf.h was written for stops the build.
idf_build_get_property(idf IDF_PATH)
set(fat "${CMAKE_CURRENT_BINARY_DIR}/fat")
if(NOT CMAKE_BUILD_EARLY_EXPANSION)
    foreach(name ff.c ff.h ffunicode.c diskio.h)
        configure_file("${idf}/components/fatfs/src/${name}" "${fat}/${name}" COPYONLY)
    endforeach()
    configure_file(ffconf.h "${fat}/ffconf.h" COPYONLY)
endif()
set(own "card.c" "back.c")
if(ISW_CARD_TRIAL)
    list(APPEND own "trial.c")
endif()
idf_component_register(SRCS ${own} "${fat}/ff.c" "${fat}/ffunicode.c"
                       INCLUDE_DIRS "include"
                       PRIV_INCLUDE_DIRS "${fat}"
                       REQUIRES common esp_partition
                       PRIV_REQUIRES esp_driver_gpio esp_driver_sdmmc mbedtls sdmmc)
target_compile_definitions(${COMPONENT_LIB} PRIVATE "ISW_BOARD_FILE=\"${ISW_BOARD}\"" "ISW_PINS_FILE=\"${ISW_PROFILE}/pins.h\"")

# FatFs has functions that these settings do not use.
set_source_files_properties("${fat}/ff.c" PROPERTIES COMPILE_OPTIONS "-Wno-unused-function")
