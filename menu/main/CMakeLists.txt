# The pins of the reader. -DISW_BOARD=<file> builds for another one.
if(NOT ISW_BOARD)
    set(ISW_BOARD "${CMAKE_CURRENT_LIST_DIR}/../../profiles/xteink-x4-pro.h")
endif()
idf_component_register(SRCS "menu_main.c" "panel.c" "screen.c"
                       EMBED_TXTFILES "../../profiles/firmwares.txt"
                       PRIV_REQUIRES common esp_partition app_update esp_driver_gpio esp_driver_spi esp_hw_support)
target_compile_definitions(${COMPONENT_LIB} PRIVATE "ISW_BOARD_FILE=\"${ISW_BOARD}\"")
