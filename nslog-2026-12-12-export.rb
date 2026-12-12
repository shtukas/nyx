#!/usr/bin/ruby

# encoding: UTF-8

require_relative "Libs/loader.rb"

# --------------------------------------------------------------------

NxObjectIO::allObjects().each{|object|
    # puts JSON.pretty_generate(object)
    if object["mikuType"] == "Permanode" then
        puts JSON.pretty_generate(object)
        directorypath = "/Users/pascal/Galaxy/Timeline/2026/NyxInitialOffering/#{object["uuid"]}"
        puts "directorypath: #{directorypath}"
        if !File.exist?(directorypath) then
            FileUtils.mkpath(directorypath)
        end
        description = object["description"]
        puts "description: #{description}"
        description_filepath = "#{directorypath}/description.txt"
        puts "description filepath: #{description_filepath}"
        File.open(description_filepath, "w"){|f| f.puts(description) }
        next
    end
    if object["mikuType"] == "NavigationNode" then
        puts JSON.pretty_generate(object)
        directorypath = "/Users/pascal/Galaxy/Timeline/2026/NyxInitialOffering/#{object["uuid"]}"
        puts "directorypath: #{directorypath}"
        if !File.exist?(directorypath) then
            FileUtils.mkpath(directorypath)
        end
        description = object["description"]
        puts "description: #{description}"
        description_filepath = "#{directorypath}/description.txt"
        puts "description filepath: #{description_filepath}"
        File.open(description_filepath, "w"){|f| f.puts(description) }
        next
    end
    if object["mikuType"] == "NxDataAionPoint" then

        #{
        #  "uuid": "c41b7432-0d4c-45e5-83f9-55ff04c4a7b1",
        #  "mikuType": "NxDataAionPoint",
        #  "random": "af7181ef46dd8a45",
        #  "datetime": "2025-01-30T19:01:03Z",
        #  "description": "As a developer, is there a language you dislike ? (Joke)",
        #  "nhash": "SHA256-234c8406fd758629c1bf548e783c25ea3ea51ba211959d4c1233ee73e6960736"
        #}

        puts JSON.pretty_generate(object)
        nhash = object["nhash"]

        PolyFunctions::linkedObjects(object).each{|linkedObject|
            if linkedObject["mikuType"] == "Permanode" or linkedObject["mikuType"] == "NavigationNode" then
                directorypath = "/Users/pascal/Galaxy/Timeline/2026/NyxInitialOffering/#{linkedObject["uuid"]}"
                puts "linked object directorypath: #{directorypath}"
                exportFolderpath = "#{directorypath}/NxDataAionPoint"
                if !File.exist?(directorypath) then
                    FileUtils.mkpath(directorypath)
                end
                FileUtils.mkpath(exportFolderpath)
                AionCore::exportHashAtFolder(Elizabeth.new(), nhash, exportFolderpath)

                description = object["description"]
                description_filepath = "#{directorypath}/NxDataAionPoint-description.txt"
                puts "description filepath: #{description_filepath}"
                File.open(description_filepath, "w"){|f| f.puts(description) }
            end
        }

        puts "nhash: #{nhash}"
        directorypath = "/Users/pascal/Galaxy/Timeline/2026/NyxInitialOffering/#{object["uuid"]}"
        puts "directorypath: #{directorypath}"
        if !File.exist?(directorypath) then
            FileUtils.mkpath(directorypath)
        end
        exportFolderpath = "#{directorypath}/NxDataAionPoint"
        if !File.exist?(directorypath) then
            FileUtils.mkpath(directorypath)
        end
        FileUtils.mkpath(exportFolderpath)
        AionCore::exportHashAtFolder(Elizabeth.new(), nhash, exportFolderpath)

        description = object["description"]
        description_filepath = "#{directorypath}/NxDataAionPoint-description.txt"
        puts "description filepath: #{description_filepath}"
        File.open(description_filepath, "w"){|f| f.puts(description) }
        next
    end

    if object["mikuType"] == "NxLink" then
        next
    end

    if object["mikuType"] == "NxDataUrl" then

        #{
        #  "uuid": "89d85b29-8f8c-44d2-bdc1-bd47e49dbf5c",
        #  "mikuType": "NxDataUrl",
        #  "random": "8b47483c1c84fa57",
        #  "datetime": "2024-02-09T07:20:48Z",
        #  "description": "Humans are insane (audio)",
        #  "url": "https://www.youtube.com/watch?v=rKUoBFHRHYw"
        #}

        puts JSON.pretty_generate(object)

        PolyFunctions::linkedObjects(object).each{|linkedObject|
            if linkedObject["mikuType"] == "Permanode" or linkedObject["mikuType"] == "NavigationNode" then
                directorypath = "/Users/pascal/Galaxy/Timeline/2026/NyxInitialOffering/#{linkedObject["uuid"]}"
                puts "linked object directorypath: #{directorypath}"
                exportFile = "#{directorypath}/NxDataUrl.txt"
                File.open(exportFile, "w"){|f| f.puts(object["url"]) }

                description = object["description"]
                description_filepath = "#{directorypath}/NxDataUrl-description.txt"
                puts "description filepath: #{description_filepath}"
                File.open(description_filepath, "w"){|f| f.puts(description) }
            end
        }

        directorypath = "/Users/pascal/Galaxy/Timeline/2026/NyxInitialOffering/#{object["uuid"]}"
        puts "directorypath: #{directorypath}"
        if !File.exist?(directorypath) then
            FileUtils.mkpath(directorypath)
        end
        exportFile = "#{directorypath}/NxDataUrl.txt"
        File.open(exportFile, "w"){|f| f.puts(object["url"]) }

        description = object["description"]
        description_filepath = "#{directorypath}/NxDataUrl-description.txt"
        puts "description filepath: #{description_filepath}"
        File.open(description_filepath, "w"){|f| f.puts(description) }
        next
    end

    if object["mikuType"] == "NxDataBeacon" then

        #{
        #  "uuid": "8e11b350-a80b-4eb0-8aaa-ec9d79e76aa8",
        #  "mikuType": "NxDataBeacon",
        #  "random": "35ebe0247978da74",
        #  "datetime": "2023-11-23T12:16:26Z",
        #  "description": "Querying the IDAPI (Identity API), the backfilling job.",
        #  "id": "8e11b350-a80b-4eb0-8aaa-ec9d79e76aa8"
        #}

        searchX = lambda{|id|
            roots = [
                "#{Config::userHomeDirectory()}/Galaxy"
            ]
            Galaxy::locationEnumerator(roots).each{|filepath|
                if File.basename(filepath)[-18, 18] == ".nyx29-beacon.json" then
                    if JSON.parse(IO.read(filepath))["id"] == id then
                        return filepath
                    end
                end
            }
            nil
        }
        id = object["id"]
        filepath = searchX.call(id)
        if filepath then
            puts "nyx fs beacon located: #{filepath}"
            folderpath = File.dirname(filepath)

            linked_descriptions = []
            PolyFunctions::linkedObjects(object).each{|linkedObject|
                if linkedObject["mikuType"] == "Permanode" then
                    linked_descriptions << linkedObject["description"]
                end
            }

            nyxobject = {
              "id" => object["uuid"],
              "description" => object["description"],
              "tags" => linked_descriptions
            }

            File.open("#{folderpath}/Nyx15.json", "w"){|f| f.puts(JSON.pretty_generate(nyxobject)) }

            puts folderpath

        else
            puts "I could not locate beacon id: #{id} within Galaxy"
            NxObjectIO::destroy(object["uuid"])
        end
        next
    end

    if object["mikuType"] == "NxDataText" then

        puts JSON.pretty_generate(object)

        #{
        #  "uuid": "6c658df5-0202-486e-abfe-57565b7ca2c5",
        #  "mikuType": "NxDataText",
        #  "random": "d454820a6dbb943f",
        #  "datetime": "2025-03-03T13:32:27Z",
        #  "description": "Gibberlink (AI communication language)",
        #  "text": "https://www.youtube.com/watch?v=EtNagNezo8w\nhttps://www.forbes.com/sites/dianehamilton/2025/02/25/what-is-gibberlink-mode-ais-secret-language-and-way-of-communicating/\n"
        #}

        PolyFunctions::linkedObjects(object).each{|linkedObject|
            if linkedObject["mikuType"] == "Permanode" or linkedObject["mikuType"] == "NavigationNode" then
                directorypath = "/Users/pascal/Galaxy/Timeline/2026/NyxInitialOffering/#{linkedObject["uuid"]}"
                puts "linked object directorypath: #{directorypath}"
                exportFile = "#{directorypath}/NxDataText.txt"
                File.open(exportFile, "w"){|f| f.puts(object["text"]) }

                description = object["description"]
                description_filepath = "#{directorypath}/NxDataText-description.txt"
                puts "description filepath: #{description_filepath}"
                File.open(description_filepath, "w"){|f| f.puts(description) }
            end
        }

        directorypath = "/Users/pascal/Galaxy/Timeline/2026/NyxInitialOffering/#{object["uuid"]}"
        puts "directorypath: #{directorypath}"
        if !File.exist?(directorypath) then
            FileUtils.mkpath(directorypath)
        end
        exportFile = "#{directorypath}/NxDataText.txt"
        File.open(exportFile, "w"){|f| f.puts(object["text"]) }

        description = object["description"]
        description_filepath = "#{directorypath}/NxDataText-description.txt"
        puts "description filepath: #{description_filepath}"
        File.open(description_filepath, "w"){|f| f.puts(description) }
        next
    end

    if object["mikuType"] == "NxNote" then

        puts JSON.pretty_generate(object)

        #{
        #  "uuid": "2110611ec0842ae360d0541da14603a1b2133a9e",
        #  "mikuType": "NxNote",
        #  "random": "f2eab16fc6680be9",
        #  "datetime": "2023-03-23T12:58:31Z",
        #  "targetuuid": "b0404217-0e66-4c29-9be6-24a84924bb14",
        #  "text": "Kent McClymont became an Engineering Manager on the Retention team at the beginning of March. He has worked hard since he joined us as a contractor back in mid-August, onboarding many new starters, building a solid team and actively contributing to our management processes."
        #}

        target = NxObjectIO::getObjectByUUIDOrNull(object["targetuuid"])
        if target then
            if target["mikuType"] == "NxDataBeacon" then
                PolyFunctions::linkedObjects(target).each{|linkedObject|
                    puts "linkedObject: #{linkedObject}"
                    directorypath = "/Users/pascal/Galaxy/Timeline/2026/NyxInitialOffering/#{linkedObject["uuid"]}"
                    puts "target directorypath: #{directorypath}"
                    exportFile = "#{directorypath}/NxNote.txt"
                    File.open(exportFile, "w"){|f| f.puts(object["text"]) }
                }
            else
                puts "target: #{target}"
                directorypath = "/Users/pascal/Galaxy/Timeline/2026/NyxInitialOffering/#{target["uuid"]}"
                puts "target directorypath: #{directorypath}"
                exportFile = "#{directorypath}/NxNote.txt"
                File.open(exportFile, "w"){|f| f.puts(object["text"]) }
            end
        else
            puts "target not found"
            LucilleCore::pressEnterToContinue()
        end
        next
    end

    if object["mikuType"] == "NxDataUniqueString" then
        next
    end

    puts JSON.pretty_generate(object)
    exit
}

puts "process completed"
