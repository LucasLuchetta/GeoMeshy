// Higher-detail static robot arm; rounded joints and links use native primitives.
model "Articulated robot arm"
style toon
expect height 0.9..1.4

roundbox foot 0.64 0.12 0.52 0.025 #28394b 0 0.06 0
torus foot_trim 0.21 0.018 32 8 #e3aa38 0 0.13 0 metal
cylinder turntable 0.17 0.1 32 #536d86 0 0.17 0
torus base_joint 0.135 0.026 28 8 #e7b743 0 0.24 0 metal

capsule lower_link 0.09 0.48 24 8 #4385c6 0 0.48 0 smooth
torus shoulder_joint 0.135 0.03 28 8 #e7b743 0 0.73 0 metal
capsule upper_link 0.075 0.4 24 8 #579ad6 0 0.77 0 smooth
torus wrist_joint 0.095 0.022 28 8 #e7b743 0 0.98 0 metal

box gripper_mount 0.19 0.09 0.15 #354d65 0 1.08 0
capsule left_finger 0.035 0.28 16 6 #d7e0e8 -0.085 1.22 0 0 0 -24 metal
mirror left_finger right_finger x
