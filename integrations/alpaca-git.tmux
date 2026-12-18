# Optional: tmux source-file ~/alpaca-git/integrations/alpaca-git.tmux
bind-key G new-window -c '#{pane_current_path}' -n 'Alpaca Git' 'alpaca-git'
