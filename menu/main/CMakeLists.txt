# The pins of the reader. -DISW_BOARD=<file> builds with those of another one. The rest stays that of the X4 Pro.
if(NOT ISW_BOARD)
    set(ISW_BOARD "${CMAKE_CURRENT_LIST_DIR}/../../profiles/xteink-x4-pro/pins.h")
endif()
idf_component_register(SRCS "menu_main.c" "keys.c" "slots.c" "screen/screen.c" "screen/words.c"
                            "panel/panel.c" "panel/wires.c" "panel/uc8179.c" "panel/uc8279.c" "panel/ssd1677.c"
                       PRIV_INCLUDE_DIRS "."
                       EMBED_TXTFILES "../../profiles/firmwares.txt"
                       PRIV_REQUIRES common bootloader_support esp_partition app_update esp_driver_gpio esp_driver_spi esp_hw_support)
target_compile_definitions(${COMPONENT_LIB} PRIVATE "ISW_BOARD_FILE=\"${ISW_BOARD}\"")
