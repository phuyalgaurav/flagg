const walletForm = document.querySelector("form[data-wallet-forward]");
if (walletForm) {
  let submitted = false;
  walletForm.addEventListener("submit", (event) => {
    if (submitted) {
      event.preventDefault();
      return;
    }
    submitted = true;
    walletForm.querySelector("button[type=submit]").disabled = true;
  });
  walletForm.requestSubmit();
}
