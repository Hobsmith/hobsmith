# Runs every script for a mistake that reviews found before (ADR-SMT-042). Each prints what it finds and fails.
bad=0
for s in hobsmith/checks/known-mistakes/*; do
    case $s in
        *.py) python3 "$s" ;;
        *.sh) sh "$s" ;;
        *) continue ;;
    esac || { echo "^ found by $s"; bad=1; }
done
exit $bad
