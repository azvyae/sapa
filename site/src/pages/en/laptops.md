## What the status means

- **Tested with Sapa** means that the light, face recognition and login were all tried on that laptop.
- **Reported to work** means that its owner wrote, about another tool, that the same setting switched on the camera light. Sapa will most likely work too.
- **Not known yet** means that the control is there and nobody has written how it went.
- **Has problems** means that there are reports of a light that stays off or flashes only once.

## What will not work

- Webcams without an infrared sensor.
- Cameras connected over MIPI, as in Microsoft Surface devices and some thin laptops with Intel IPU6 or newer.
- Cameras that need a secret command from their maker. Sapa does not guess commands, because that has broken people's cameras.
- ARM laptops, for now.

Not sure which camera you have? Follow [how to check for an infrared camera](/en/ir-camera-linux).
