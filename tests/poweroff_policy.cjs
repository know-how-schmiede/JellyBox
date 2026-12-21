// Evaluate the actual generated rule with synthetic polkit subjects; no OS calls.
const fs = require('node:fs');
const vm = require('node:vm');
const assert = require('node:assert/strict');
let callback;
let cgroup = '0::/user.slice/user-1000.slice/user@1000.service/app.slice/jellybox.service\n';
const context = {polkit: {
    addRule: rule => { callback = rule; },
    Result: {YES: 'yes'},
    spawn: args => {
        assert.deepEqual(Array.from(args), ['/usr/bin/cat', '/proc/123/cgroup']);
        if (cgroup === null) throw Error('process gone');
        return cgroup;
    }
}};
vm.runInNewContext(fs.readFileSync(process.argv[2], 'utf8'), context);
const subject = {user: process.argv[3], pid: 123};
for (const id of ['org.freedesktop.login1.power-off', 'org.freedesktop.login1.power-off-multiple-sessions']) {
    assert.equal(callback({id}, subject), 'yes');
}
for (const id of ['org.freedesktop.login1.reboot', 'org.freedesktop.login1.power-off-ignore-inhibit', 'unrelated']) {
    assert.equal(callback({id}, subject), undefined);
}
assert.equal(callback({id: 'org.freedesktop.login1.power-off'}, {...subject, user: 'someone_else'}), undefined);
for (const group of ['0::/system.slice/jellybox.service\n', '0::/user.slice/user-1000.slice/user@1000.service/app.slice/other.service\n', '0::/user.slice/user-1000.slice/user@1000.service/app.slice/jellybox.service-extra\n', null]) {
    cgroup = group;
    assert.equal(callback({id: 'org.freedesktop.login1.power-off'}, subject), undefined);
}
console.log('PASS: poweroff rule allows only the selected user service and two poweroff actions; errors deny.');
