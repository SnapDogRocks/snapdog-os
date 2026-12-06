################################################################################
#
# snapdog-users
#
################################################################################

define SNAPDOG_USERS_USERS
    audio 2001 audio 2001 * - - - Audio hardware
    - - snapdog-knx 2002 - - - - Local KNX management
endef

$(eval $(generic-package))
