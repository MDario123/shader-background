This is a utility to make backgrounds in a Wayland environment.
It takes a WGSL shader an a Lua configuration.

# Example Usage

```sh
cargo run -- ./example_config
```

# Configuration

## Shader

```lua
-- Absolute path to the shader file
Config.shader_path = "",
-- Array containing amount of floats for each bind group (other parameters are currently not supported)
Config.bind_groups = {}
```

## Events

```lua
Config.events = {
    frame = function(secs_elapsed) end,
    pointer = {
        enter = function() end,
        leave = function() end,
        motion = function(position_x, position_y) end,
        press = function(position_x, position_y, button) end,
        release = function(button) end,
        axis = function() end,
    },
}
```

# Details

It works in what I think is the most intuitive way.
It creates a [Wayland background layer](https://wayland.app/protocols/wlr-layer-shell-unstable-v1#zwlr_layer_shell_v1:enum:layer), subscribes to some events, and offers hooks to lua.
