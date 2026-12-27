# Supported devices

Sapa works with USB cameras that offer Microsoft's *face authentication* control, the one Windows itself uses to switch the infrared light on. Cameras that light up on their own work too.

## Tested with Sapa

| Device | Camera | Light |
| --- | --- | --- |
| Lenovo Yoga Pro 7 14IRH8 (82Y7) | `174f:181d` | Blinks, found automatically |

Yours works? Please [open an issue](https://github.com/azvyae/sapa/issues/new) with the output of `sapa report` and it goes on this list.

## Reported by others to work with the same control

Not tested with Sapa. Owners of these devices reported that exactly the setting Sapa uses turned their light on.

| Device | Camera | Source |
| --- | --- | --- |
| Lenovo ThinkPad X1 Carbon Gen 9 | | [#18](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/18) |
| Lenovo ThinkPad P16s Gen 2 | `04f2:b7c0` | [#301](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/301), steady light |
| Lenovo ThinkBook 16 G7 IML | | [#232](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/232) |
| Lenovo ThinkBook 16p G6 IAX | | [#269](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/269) |
| Lenovo Yoga 7 16IRL8 | | [#133](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/133) |
| Lenovo Yoga 9 2-in-1 14IMH9 | `04f2:b7ed` | [#181](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/181) |
| Lenovo Yoga Pro 7 14APH8 | | [#149](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/149) |
| Lenovo Yoga Slim 7 14ARE05 | | [#71](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/71) |
| Lenovo IdeaPad Pro 5 14AHP9 | `5986:2169` | [#182](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/182), [#228](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/228), forgets the setting after each use |
| Lenovo IdeaPad Pro 5 16IPH11 | `5986:2183` | [#301](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/301), needs the colour camera running too, which Sapa tries |
| Lenovo Legion 5 15AKP10 | `30c9:00ec` | [#301](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/301) |
| Dell Inspiron 7630 | | [#255](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/255) |
| Dell Precision 5560 | | [#299](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/299) |
| NexiGo HelloCam N930W (USB webcam) | | [#134](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/134) |
| Yeelight Screen Light Ultra (USB) | `09da:2703` | [#307](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/307) |

## Has the control, result unknown

| Device | Camera | Source |
| --- | --- | --- |
| Lenovo ThinkPad X13 Yoga Gen 4 | `5986:118c` | [#301](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/301) |

## Reported problems

| Device | Camera | What happens |
| --- | --- | --- |
| Dell 14 Plus DB14250 | `0c45:6a27` | Has the control, but the light stays off ([#308](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/308)) |
| HP Envy x360 15-fh0, Asus Zenbook S 16 UM5606 | | Flashes for half a second, then stops ([#195](https://github.com/EmixamPP/linux-enable-ir-emitter/issues/195)) |

## Will not work

- Webcams without an infrared sensor.
- Cameras connected over MIPI instead of USB, such as in Microsoft Surface devices and some thin laptops with Intel IPU6 or newer. `sapa report` does not list them.
- Cameras that need a vendor's own command. Sapa does not guess commands, because that has broken cameras.
- ARM laptops, for now.

Howdy keeps a [list of cameras](https://github.com/boltgolt/howdy/wiki/Cameras-that-have-been-verified-to-work-with-Howdy) that includes models lighting up on their own.
