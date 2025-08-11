function startRegistration(username) {
  return fetch("/register_start/" + encodeURIComponent(username), {
    method: "POST",
  });
}

function createRegistryCredential(options) {
  options.publicKey.challenge = Base64.toUint8Array(
    options.publicKey.challenge
  );

  options.publicKey.user.id = Base64.toUint8Array(options.publicKey.user.id);

  options.publicKey.excludeCredentials?.forEach((listItem) => {
    listItem.id = Base64.toUint8Array(listItem.id);
  });

  return navigator.credentials.create({
    publicKey: options.publicKey,
  });
}

const completeRegistration = (credential) => {
  return fetch("/register_finish", {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
    },
    body: JSON.stringify({
      id: credential.id,
      rawId: Base64.fromUint8Array(new Uint8Array(credential.rawId), true),
      type: credential.type,
      response: {
        attestationObject: Base64.fromUint8Array(
          new Uint8Array(credential.response.attestationObject),
          true
        ),
        clientDataJSON: Base64.fromUint8Array(
          new Uint8Array(credential.response.clientDataJSON),
          true
        ),
      },
    }),
  });
};

const showRegistrationOutcome = (response) => {
  const flash_message = document.getElementById("flash_message");

  if (response.ok) {
    flash_message.innerHTML = "Successfully registered!";
  } else {
    flash_message.innerHTML = "Error whilst registering!";
  }
};

function register() {
  let username = document.getElementById("username").value;
  if (username === "") {
    alert("Please enter a username");
    return;
  }

  return startRegistration(username)
    .then((response) => response.json())
    .then(createRegistryCredential)
    .then(completeRegistration)
    .then(showRegistrationOutcome);
}

function startAuthentication(username) {
  return fetch("/login_start/" + encodeURIComponent(username), {
    method: "POST",
  });
}

function createAuthenticationCredential(options) {
  options.publicKey.challenge = Base64.toUint8Array(
    options.publicKey.challenge
  );

  options.publicKey.allowCredentials?.forEach((listItem) => {
    listItem.id = Base64.toUint8Array(listItem.id);
  });

  return navigator.credentials.get({
    publicKey: options.publicKey,
  });
}

function completeAuthentication(assertion) {
  return fetch("/login_finish", {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
    },
    body: JSON.stringify({
      id: assertion.id,
      rawId: Base64.fromUint8Array(new Uint8Array(assertion.rawId), true),
      type: assertion.type,
      response: {
        authenticatorData: Base64.fromUint8Array(
          new Uint8Array(assertion.response.authenticatorData),
          true
        ),
        clientDataJSON: Base64.fromUint8Array(
          new Uint8Array(assertion.response.clientDataJSON),
          true
        ),
        signature: Base64.fromUint8Array(
          new Uint8Array(assertion.response.signature),
          true
        ),
        userHandle: Base64.fromUint8Array(
          new Uint8Array(assertion.response.userHandle),
          true
        ),
      },
    }),
  });
}

const showAuthenticationOutcome = (response) => {
  const flash_message = document.getElementById("flash_message");

  if (response.ok) {
    flash_message.innerHTML = "Successfully logged in!";
  } else {
    flash_message.innerHTML = "Error whilst logging in!";
  }
};

function login() {
  let username = document.getElementById("username").value;
  if (username === "") {
    alert("Please enter a username");
    return;
  }

  return startAuthentication(username).then((response) => {
    if (!response.ok) {
      showAuthenticationOutcome(response);
      return;
    }

    return response
      .json()
      .then(createAuthenticationCredential)
      .then(completeAuthentication)
      .then((response) => {
        window.location.href =
          new URLSearchParams(window.location.search).get("next") ?? "/";
      })
      .catch(() => showAuthenticationOutcome(response));
  });
}
