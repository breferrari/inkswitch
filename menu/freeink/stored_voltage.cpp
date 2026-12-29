// In place of the SDK's UcVcom.cpp, which keeps readings of the panel's voltage in nvs. That belongs to the firmwares,
// so the menu neither reads nor writes it, and each driver uses the value it has for a panel without readings.
#include "driver/UcVcom.h"

namespace freeink {

uint8_t ucVcomFromHistory(uint8_t fallback)
{
    return fallback;
}

bool ucRecordVcomReading(EpdBus &, ucvcom::Window)
{
    return false;
}

} // namespace freeink
