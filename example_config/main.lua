local function get_brightness()
  local function read_file(path)
    local file = io.open(path, "r")
    if not file then
      return nil
    end

    local content = file:read("*a")
    file:close()

    return tonumber(content)
  end

  local backlight_dir = "/sys/class/backlight"

  -- Find first backlight device
  local handle = io.popen("ls " .. backlight_dir)
  local device = handle:read("*l")
  handle:close()

  if not device then
    error("No backlight device found")
  end

  local brightness = read_file(backlight_dir .. "/" .. device .. "/brightness")
  local max_brightness = read_file(backlight_dir .. "/" .. device .. "/max_brightness")

  local brightness_fraction = brightness / max_brightness
  return brightness_fraction
end

local left_click = 272

local moon_radius = 0.06
local moon_base_y = 0.7

local using_pointer = false

local resolution_x = 1920.0
local resolution_y = 1080.0
local time = 0.0
local moon_x = 0.7
local moon_phase = 0.0

-- How much does the Moon move in a full second, 1 is the entire screen
local moon_speed = 1 / 90

local function arc(x)
  return math.sin(x * 3.14) * 0.1
end

local function update_data()
  Data = {
    { resolution_x, resolution_y, time, moon_phase, moon_x, moon_base_y + arc(moon_x), moon_radius, 0 },
  }
end

Config = {
  monitor = "eDP-1",
  shader_path = os.getenv("PWD") .. "/example_config/shader.wgsl",
  bind_groups = { 8 },
  events = {
    frame = function(delta)
      moon_phase = 1- get_brightness() / 2
      if using_pointer == false then
        local new_x = moon_x + delta * moon_speed

        if new_x > 1 + moon_radius then
          new_x = -moon_radius
        end
        moon_x = new_x
      end
      update_data()
    end,
    pointer = {
      leave = function()
        using_pointer = false
      end,
      release = function(button)
        if button == left_click then
          using_pointer = false
        end
      end,
      press = function(x, y, button)
        x = x / resolution_x
        y = 1 - y / resolution_y
        if button == left_click then
          local delta_x = moon_x - x
          local delta_y = moon_base_y + arc(x) - y
          local dist_to_moon_sqr = delta_x * delta_x + delta_y * delta_y

          if dist_to_moon_sqr < moon_radius * moon_radius then
            using_pointer = true
          end
        end
      end,
      motion = function(x, y)
        x = x / resolution_x
        y = 1 - y / resolution_y

        if using_pointer then
          moon_x = x
          moon_base_y = y - arc(x)
          print(moon_base_y)
        end
      end,
    },
  },
}

update_data()
