# Nokhwa Rerun Test
## Final result
Setting profile.dev.opt-level = 1 in Cargo.toml fixed the issue. Looks like something to do with image processing needs a higher opt-level than what the cargo debug profile gives by default.

## Explanation and my results
This is a simple test repo showing a potential latency issue inside of rerun. Still to be determined if this is an issue with Rerun itself or a problem with my setup.

Here is a video showing a test run that demonstrates the latency issue:
https://youtu.be/KpX9HFoWjC8

Sadly, due to the show-image crate having a general distaste for my existence (not really its fault) I can only show the image from the perspective of rerun and not the live view. I can say with confidence that I am not capable of being as still as I look in the camera feed.

## Setup
To run this yourself, you will first need a Linux machine equipped with a webcam. (Both of these are important bc the test software only supports the v4l input backend atm).
A shell.nix has been provided for convenience that should contain most, if not all the packages needed for this to run. Realistically, this should run fine on most Linux machines that have Rerun installed with no issues. I run NixOS, so the nix shell is needed for me to run it properly.

From here, a simple `cargo run` command should see the test working perfectly.
