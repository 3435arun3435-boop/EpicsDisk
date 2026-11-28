/*
 * NexaDesk Phase 2 — Non-invasive SDL3 Gamepad & Haptics Hardware Probe
 * Probes physical joystick/gamepad enumeration, runtime capability flags,
 * resting axis snapshot, and physical rumble vs. trigger-haptics behavior.
 */

#include <SDL3/SDL.h>
#include <stdio.h>

static const char *conn_state_str(SDL_JoystickConnectionState state) {
    switch (state) {
        case SDL_JOYSTICK_CONNECTION_WIRED: return "wired";
        case SDL_JOYSTICK_CONNECTION_WIRELESS: return "wireless";
        case SDL_JOYSTICK_CONNECTION_UNKNOWN: return "unknown";
        default: return "invalid";
    }
}

static const char *bool_str(bool val) {
    return val ? "true" : "false";
}

int main(void) {
    if (!SDL_Init(SDL_INIT_JOYSTICK | SDL_INIT_GAMEPAD)) {
        fprintf(stderr, "SDL_Init failed: %s\n", SDL_GetError());
        return 1;
    }

    SDL_PumpEvents();
    SDL_UpdateGamepads();

    int joy_count = 0;
    SDL_JoystickID *joys = SDL_GetJoysticks(&joy_count);
    printf("=== SDL3 Hardware Probe (%s) ===\n", SDL_GetRevision());
    printf("Raw joysticks detected: %d\n", joy_count);
    for (int i = 0; i < joy_count; ++i) {
        SDL_JoystickID jid = joys[i];
        const char *jname = SDL_GetJoystickNameForID(jid);
        Uint16 vid = SDL_GetJoystickVendorForID(jid);
        Uint16 pid = SDL_GetJoystickProductForID(jid);
        printf("  [Joystick #%d] id=%u name=\"%s\" vid=0x%04x pid=0x%04x is_gamepad=%s\n",
               i, (unsigned)jid, jname ? jname : "(null)", vid, pid,
               bool_str(SDL_IsGamepad(jid)));
    }
    SDL_free(joys);

    int pad_count = 0;
    SDL_JoystickID *pads = SDL_GetGamepads(&pad_count);
    printf("Mapped gamepads detected: %d\n", pad_count);
    for (int i = 0; i < pad_count; ++i) {
        SDL_JoystickID id = pads[i];
        SDL_Gamepad *gp = SDL_OpenGamepad(id);
        if (!gp) {
            fprintf(stderr, "  [Gamepad #%d] SDL_OpenGamepad failed: %s\n", i, SDL_GetError());
            continue;
        }

        const char *name = SDL_GetGamepadName(gp);
        const char *type_s = SDL_GetGamepadStringForType(SDL_GetGamepadType(gp));
        Uint16 vid = SDL_GetGamepadVendor(gp);
        Uint16 pid = SDL_GetGamepadProduct(gp);
        Uint16 ver = SDL_GetGamepadProductVersion(gp);
        SDL_JoystickConnectionState cstate = SDL_GetGamepadConnectionState(gp);
        int pct = -1;
        SDL_PowerState pstate = SDL_GetGamepadPowerInfo(gp, &pct);

        SDL_PropertiesID props = SDL_GetGamepadProperties(gp);
        bool cap_rumble = SDL_GetBooleanProperty(props, SDL_PROP_GAMEPAD_CAP_RUMBLE_BOOLEAN, false);
        bool cap_trig = SDL_GetBooleanProperty(props, SDL_PROP_GAMEPAD_CAP_TRIGGER_RUMBLE_BOOLEAN, false);
        bool cap_mono_led = SDL_GetBooleanProperty(props, SDL_PROP_GAMEPAD_CAP_MONO_LED_BOOLEAN, false);
        bool cap_rgb_led = SDL_GetBooleanProperty(props, SDL_PROP_GAMEPAD_CAP_RGB_LED_BOOLEAN, false);
        bool cap_player_led = SDL_GetBooleanProperty(props, SDL_PROP_GAMEPAD_CAP_PLAYER_LED_BOOLEAN, false);

        printf("\n--- Gamepad #%d (instance_id=%u) ---\n", i, (unsigned)id);
        printf("  Name            : %s\n", name ? name : "(null)");
        printf("  Type            : %s\n", type_s ? type_s : "unknown");
        printf("  VID:PID (Ver)   : 0x%04x:0x%04x (0x%04x)\n", vid, pid, ver);
        printf("  Transport       : %s\n", conn_state_str(cstate));
        printf("  Power           : state=%d percent=%d\n", (int)pstate, pct);
        printf("  Cap Rumble      : %s\n", bool_str(cap_rumble));
        printf("  Cap Trig Rumble : %s\n", bool_str(cap_trig));
        printf("  Cap LEDs        : mono=%s rgb=%s player=%s\n",
               bool_str(cap_mono_led), bool_str(cap_rgb_led), bool_str(cap_player_led));

        printf("  Resting Axes    : LX=%d LY=%d RX=%d RY=%d LT=%d RT=%d\n",
               SDL_GetGamepadAxis(gp, SDL_GAMEPAD_AXIS_LEFTX),
               SDL_GetGamepadAxis(gp, SDL_GAMEPAD_AXIS_LEFTY),
               SDL_GetGamepadAxis(gp, SDL_GAMEPAD_AXIS_RIGHTX),
               SDL_GetGamepadAxis(gp, SDL_GAMEPAD_AXIS_RIGHTY),
               SDL_GetGamepadAxis(gp, SDL_GAMEPAD_AXIS_LEFT_TRIGGER),
               SDL_GetGamepadAxis(gp, SDL_GAMEPAD_AXIS_RIGHT_TRIGGER));

        SDL_ClearError();
        bool rumble_ok = SDL_RumbleGamepad(gp, 0x5000, 0x5000, 350);
        printf("  Rumble Pulse    : %s", bool_str(rumble_ok));
        if (!rumble_ok) {
            printf(" (err: %s)", SDL_GetError());
        }
        printf("\n");
        if (rumble_ok) {
            SDL_Delay(400);
            SDL_RumbleGamepad(gp, 0, 0, 0);
        }

        SDL_ClearError();
        bool trig_ok = SDL_RumbleGamepadTriggers(gp, 0x4000, 0x4000, 250);
        printf("  Trigger Rumble  : %s", bool_str(trig_ok));
        if (!trig_ok) {
            printf(" (err: %s)", SDL_GetError());
        }
        printf("\n");
        if (trig_ok) {
            SDL_Delay(300);
            SDL_RumbleGamepadTriggers(gp, 0, 0, 0);
        }

        SDL_CloseGamepad(gp);
    }
    SDL_free(pads);

    SDL_Quit();
    return 0;
}
