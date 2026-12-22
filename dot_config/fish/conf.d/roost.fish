# roost: load the team inference key — https://github.com/cerulean-works/roost
if test -r ~/.config/roost/key
    set -gx ROOST_KEY (cat ~/.config/roost/key)
end
