include("${CMAKE_CURRENT_LIST_DIR}/../../profiles/xteink-x4-pro/touch.cmake")
idf_component_register(SRCS "menu_main.c" "keys.c" "slots.c" "screen/screen.c" "screen/words.c"
                            "panel/panel.c" "panel/ask.c" "panel/freeink.cpp"
                            "touch/touch.c" "touch/${ISW_TOUCH_CHIP}.c"
                       PRIV_INCLUDE_DIRS "."
                       EMBED_TXTFILES "../../profiles/firmwares.txt"
                       PRIV_REQUIRES freeink common bootloader_support esp_partition app_update esp_driver_gpio esp_driver_i2c esp_hw_support)
target_compile_definitions(${COMPONENT_LIB} PRIVATE "ISW_BOARD_FILE=\"${ISW_BOARD}\"")
if(ISW_CARD_TRIAL)
    target_link_libraries(${COMPONENT_LIB} PRIVATE idf::card)
    target_compile_definitions(${COMPONENT_LIB} PRIVATE ISW_CARD_TRIAL=1)
endif()
