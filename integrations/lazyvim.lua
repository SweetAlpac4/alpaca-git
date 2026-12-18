-- Optional mapping for ~/.config/nvim/lua/config/keymaps.lua
vim.keymap.set("n", "<leader>ag", function()
  vim.cmd("tabnew")
  vim.cmd("terminal alpaca-git")
  vim.cmd("startinsert")
end, { desc = "Alpaca Git" })
