#!/usr/bin/env ruby

def butler_push(build)
  puts `butler push export/notetris-#{build}.zip adamico/notetris:#{build}`
end

puts `nekomata export`
butler_push("linux")
butler_push("macos")
butler_push("windows")
butler_push("web")
