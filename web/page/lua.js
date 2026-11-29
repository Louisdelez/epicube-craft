// Les scripts Lua des mods, dans la page : un interprete (fengari) par mod, ferme comme sur ordinateur.
// Ni fichiers, ni reseau, ni systeme ; un script ne peut agir que par la fonction `_call` que le jeu lui donne.
(function () {
  "use strict";
  const { lua, lauxlib, lualib, to_luastring, to_jsstring } = window.fengari;
  const states = new Map();
  let next = 1;

  function push(L, v) {
    if (v === null || v === undefined) lua.lua_pushnil(L);
    else if (typeof v === "boolean") lua.lua_pushboolean(L, v);
    else if (typeof v === "number") {
      // Un nombre entier reste entier en Lua : « 5 », pas « 5.0 ».
      if (Number.isInteger(v) && Math.abs(v) < 2147483648) lua.lua_pushinteger(L, v);
      else lua.lua_pushnumber(L, v);
    } else lua.lua_pushstring(L, to_luastring(String(v)));
  }

  function pull(L, i) {
    switch (lua.lua_type(L, i)) {
      case lua.LUA_TNIL: case lua.LUA_TNONE: return null;
      case lua.LUA_TBOOLEAN: return lua.lua_toboolean(L, i);
      case lua.LUA_TNUMBER: return lua.lua_tonumber(L, i);
      case lua.LUA_TSTRING: return to_jsstring(lua.lua_tostring(L, i));
      default: return undefined;
    }
  }

  function message(L) {
    const text = lua.lua_type(L, -1) === lua.LUA_TSTRING ? to_jsstring(lua.lua_tostring(L, -1)) : "erreur";
    lua.lua_pop(L, 1);
    return text;
  }

  window.epicubeLuaLoad = function (name, prelude, source, call) {
    const L = lauxlib.luaL_newstate();
    const st = { L, deadline: performance.now() + 2000, handle: 0 };
    for (const [lib, open] of [["_G", lualib.luaopen_base], ["table", lualib.luaopen_table], ["string", lualib.luaopen_string], ["math", lualib.luaopen_math], ["utf8", lualib.luaopen_utf8]]) {
      lauxlib.luaL_requiref(L, to_luastring(lib), open, 1);
      lua.lua_pop(L, 1);
    }
    for (const gone of ["dofile", "loadfile", "load", "loadstring", "require", "collectgarbage"]) {
      lua.lua_pushnil(L);
      lua.lua_setglobal(L, to_luastring(gone));
    }
    lua.lua_getglobal(L, to_luastring("string"));
    lua.lua_pushnil(L);
    lua.lua_setfield(L, -2, to_luastring("dump"));
    lua.lua_pop(L, 1);
    // Un script trop lent est interrompu.
    lua.lua_sethook(L, function (L) {
      if (performance.now() > st.deadline) lauxlib.luaL_error(L, to_luastring("le script a mis trop de temps : interrompu"));
    }, lua.LUA_MASKCOUNT, 1000);
    lua.lua_pushjsfunction(L, function (L) {
      const n = lua.lua_gettop(L);
      const op = lua.lua_tointeger(L, 1);
      const args = [];
      for (let i = 2; i <= n; i++) {
        const v = pull(L, i);
        if (v === undefined) return lauxlib.luaL_error(L, to_luastring("valeur de type " + to_jsstring(lua.lua_typename(L, lua.lua_type(L, i))) + " non acceptée ici"));
        args.push(v);
      }
      let out, failed = null;
      try { out = call(op, args); } catch (e) { failed = String((e && e.message) || e); }
      if (failed !== null) return lauxlib.luaL_error(L, to_luastring(failed));
      for (const v of out) push(L, v);
      return out.length;
    });
    lua.lua_setglobal(L, to_luastring("_call"));

    if (lauxlib.luaL_loadbuffer(L, to_luastring(prelude), null, to_luastring("=jeu")) !== lua.LUA_OK || lua.lua_pcall(L, 0, 1, 0) !== lua.LUA_OK) throw message(L);
    st.handle = lauxlib.luaL_ref(L, lua.LUA_REGISTRYINDEX);
    // Le texte d'un script, jamais du code deja compile.
    const text = to_luastring(source);
    if (lauxlib.luaL_loadbufferx(L, text, text.length, to_luastring("=" + name), to_luastring("t")) !== lua.LUA_OK || lua.lua_pcall(L, 0, 0, 0) !== lua.LUA_OK) throw message(L);
    const id = next++;
    states.set(id, st);
    return id;
  };

  window.epicubeLuaHandle = function (id, kind, args, ms) {
    const st = states.get(id);
    if (!st) throw "mod arrêté";
    const L = st.L;
    const base = lua.lua_gettop(L);
    st.deadline = performance.now() + ms;
    lua.lua_rawgeti(L, lua.LUA_REGISTRYINDEX, st.handle);
    lua.lua_pushinteger(L, kind);
    for (const v of args) push(L, v);
    if (lua.lua_pcall(L, args.length + 1, lua.LUA_MULTRET, 0) !== lua.LUA_OK) {
      const text = message(L);
      lua.lua_settop(L, base);
      throw text;
    }
    const out = [];
    for (let i = base + 1; i <= lua.lua_gettop(L); i++) {
      const v = pull(L, i);
      out.push(v === undefined ? null : v);
    }
    lua.lua_settop(L, base);
    return out;
  };

  window.epicubeLuaDrop = function (id) {
    states.delete(id);
  };
})();
