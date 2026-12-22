# Verification

Start from independently written inputs. Translate each direction from
its own original. Compare the bytes, check the return spelling and make
sure the next pass is stable. For intentional loss, check the omitted
range and the text that remains.

Exercise nearby failures and their source locations. Give the verifier
plausible but wrong outputs to catch changes that still parse.

Keep library checks independent of the executable. Exercise file effects
in disposable directories and compare both the result and untouched
inputs. Use snapshots for presentation. Never derive expected
translations from the converter being tested.
