#! /usr/bin/env node

const panrelease = require('../pkg/panrelease.js');
process.exitCode = panrelease.run(['panrelease', ...process.argv.slice(2)]);
